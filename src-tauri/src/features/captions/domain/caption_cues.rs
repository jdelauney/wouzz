// Des segments de parole (texte, début, fin) aux répliques des sous-titres, puis au texte `.srt`.
// Domaine pur : aucune dépendance à whisper, au disque ni à l'horloge, donc testable sans modèle.
//
// Règles (spec US-012) : une réplique tient en 2 lignes de 42 caractères au plus, reste affichée de
// 1 à 7 secondes, et ne chevauche jamais la suivante. Les temps de whisper sont repris tels quels :
// ils sont déjà sur l'horloge de la vidéo (la copie de la voix est calée sur `AvClock`).

/// Caractères par ligne (« environ 42 » dans la spec : coupé entre deux mots).
pub const MAX_LINE_CHARS: usize = 42;
/// Lignes par réplique.
pub const MAX_LINES: usize = 2;
/// Durée minimale d'une réplique, quand la suivante lui laisse la place.
pub const MIN_CUE_MS: i64 = 1_000;
/// Durée maximale d'une réplique.
pub const MAX_CUE_MS: i64 = 7_000;

/// Au-delà de cette probabilité de silence (réglage par défaut de whisper.cpp), un segment est une
/// invention de whisper sur un silence (« Sous-titres réalisés par… ») et n'est pas gardé.
pub const MAX_NO_SPEECH_PROBABILITY: f32 = 0.6;

/// Vrai si le segment est de la vraie parole : un texte, et whisper ne le juge pas dit sur du silence.
/// Une probabilité inconnue (non numérique) compte comme du silence.
pub fn is_speech(text: &str, no_speech_probability: f32) -> bool {
    !text.trim().is_empty() && no_speech_probability < MAX_NO_SPEECH_PROBABILITY
}

/// Un jeton de whisper (morceau de mot ou jeton spécial) et l'instant où il est dit selon le calage
/// mot par mot (DTW), en millisecondes ; négatif quand whisper ne l'a pas daté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenTiming {
    pub text: String,
    pub dtw_ms: i64,
}

impl TokenTiming {
    /// Un vrai morceau de mot : ni jeton spécial (`[_BEG_]`, `<|fr|>`), ni ponctuation seule.
    fn is_word(&self) -> bool {
        let text = self.text.trim();
        let is_special = text.starts_with("[_") || text.starts_with("<|");
        !is_special && text.chars().any(char::is_alphanumeric)
    }
}

/// Début d'une réplique : l'instant du premier mot réel daté du segment, car whisper ne date le
/// segment lui-même que sur une grille de 1 à 2 s (écart mesuré de -3,2 à +1,4 s de la parole).
/// Sans mot daté, le début du segment ; jamais après la fin du segment.
pub fn speech_start_ms(segment_start_ms: i64, segment_end_ms: i64, tokens: &[TokenTiming]) -> i64 {
    let first_word_ms = tokens
        .iter()
        .find(|token| token.dtw_ms >= 0 && token.is_word())
        .map(|token| token.dtw_ms);
    first_word_ms
        .unwrap_or(segment_start_ms)
        .min(segment_end_ms)
}

/// Le `.srt` d'une vidéo : même dossier, même nom, extension `.srt` (il suit la vidéo renommée).
pub fn srt_path_of(video: &std::path::Path) -> std::path::PathBuf {
    video.with_extension("srt")
}

/// Un passage de parole tel que le transcripteur le rend, en millisecondes sur l'horloge de la vidéo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

/// Une réplique affichée : une ou deux lignes, de `start_ms` à `end_ms`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub lines: Vec<String>,
}

/// L'ensemble des répliques d'une vidéo, dans l'ordre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptionCues {
    cues: Vec<Cue>,
}

impl CaptionCues {
    /// Découpe chaque segment en répliques lisibles, puis règle leurs durées et leurs chevauchements.
    pub fn from_segments(segments: &[Segment]) -> Self {
        let mut cues: Vec<Cue> = segments.iter().flat_map(cues_of_segment).collect();
        fix_timing(&mut cues);
        Self { cues }
    }

    /// Des répliques déjà prêtes (relues d'un `.srt` puis corrigées) : aucun redécoupage, les heures
    /// sont reprises telles quelles. Le format écrit reste celui de `to_srt`.
    pub fn from_cues(cues: Vec<Cue>) -> Self {
        Self { cues }
    }

    pub fn cues(&self) -> &[Cue] {
        &self.cues
    }

    /// Sans réplique, aucun fichier ne s'écrit.
    pub fn is_empty(&self) -> bool {
        self.cues.is_empty()
    }

    /// Le contenu du fichier `.srt` : numéro, `HH:MM:SS,mmm --> HH:MM:SS,mmm`, lignes, ligne vide.
    pub fn to_srt(&self) -> String {
        let mut text = String::new();
        for (index, cue) in self.cues.iter().enumerate() {
            text.push_str(&format!(
                "{}\n{} --> {}\n{}\n\n",
                index + 1,
                format_timestamp(cue.start_ms),
                format_timestamp(cue.end_ms),
                cue.lines.join("\n"),
            ));
        }
        text
    }
}

/// `HH:MM:SS,mmm` ; un temps négatif vaut zéro.
pub fn format_timestamp(milliseconds: i64) -> String {
    let total = milliseconds.max(0);
    let (hours, minutes) = (total / 3_600_000, total / 60_000 % 60);
    let (seconds, millis) = (total / 1_000 % 60, total % 1_000);
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}

/// Un segment devient une ou plusieurs répliques : son temps est partagé selon la longueur du texte.
fn cues_of_segment(segment: &Segment) -> Vec<Cue> {
    let chunks: Vec<Vec<String>> = wrap_lines(&segment.text)
        .chunks(MAX_LINES)
        .map(<[String]>::to_vec)
        .collect();
    let weights: Vec<i64> = chunks.iter().map(|lines| char_total(lines)).collect();
    let total_weight: i64 = weights.iter().sum();
    let duration = (segment.end_ms - segment.start_ms).max(0);
    let mut done = 0;
    let mut cues = Vec::with_capacity(chunks.len());
    for (lines, weight) in chunks.into_iter().zip(weights) {
        let start_ms = segment.start_ms + duration * done / total_weight;
        done += weight;
        let end_ms = segment.start_ms + duration * done / total_weight;
        cues.push(Cue {
            start_ms,
            end_ms,
            lines,
        });
    }
    cues
}

fn char_total(lines: &[String]) -> i64 {
    lines.iter().map(|line| line.chars().count() as i64).sum()
}

/// Coupe le texte en lignes de 42 caractères au plus, entre deux mots ; un mot plus long que
/// la ligne est coupé en son milieu plutôt que de la dépasser.
fn wrap_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace().flat_map(split_long_word) {
        let needed = current.chars().count() + 1 + word.chars().count();
        if !current.is_empty() && needed > MAX_LINE_CHARS {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(&word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn split_long_word(word: &str) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    letters
        .chunks(MAX_LINE_CHARS)
        .map(|part| part.iter().collect())
        .collect()
}

/// Durée de 1 à 7 s et aucun chevauchement : chaque réplique démarre après la précédente, dure au
/// moins 1 s (si la suivante lui laisse la place), au plus 7 s, et s'arrête où la suivante commence.
fn fix_timing(cues: &mut [Cue]) {
    let next_starts: Vec<Option<i64>> = (0..cues.len())
        .map(|index| cues.get(index + 1).map(|next| next.start_ms))
        .collect();
    let mut previous_end = i64::MIN;
    for (cue, next_start) in cues.iter_mut().zip(next_starts) {
        cue.start_ms = cue.start_ms.max(previous_end);
        let wanted = cue
            .end_ms
            .clamp(cue.start_ms + MIN_CUE_MS, cue.start_ms + MAX_CUE_MS);
        cue.end_ms = match next_start {
            Some(next) if next > cue.start_ms => wanted.min(next),
            _ => wanted,
        };
        previous_end = cue.end_ms;
    }
}
