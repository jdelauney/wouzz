// Les sous-titres tels que le créateur les corrige (US-033) : une phrase par réplique du `.srt`, dont
// seul le texte change. Domaine pur : aucun accès au disque ni à la fenêtre, donc testable seul.
//
// Règles : les heures ne changent jamais ; un texte tient en 2 lignes de 42 caractères au plus (celles
// de `caption_cues.rs`, US-012) et sans caractère de contrôle ; une phrase vidée est retirée à
// l'écriture, les numéros du `.srt` sont refaits.

use super::caption_cues::{CaptionCues, Cue, MAX_LINE_CHARS, MAX_LINES};

const SECONDS_PER_MINUTE: i64 = 60;
const MINUTES_PER_HOUR: i64 = 60;
/// Longueur maximale, en caractères, du texte cherché et du texte de remplacement.
const MAX_REPLACE_CHARS: usize = 84;

/// Une phrase : ses heures (lues dans le `.srt`, jamais modifiées) et son texte, lignes séparées par `\n`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditedCue {
    start_ms: i64,
    end_ms: i64,
    text: String,
}

impl EditedCue {
    pub fn start_ms(&self) -> i64 {
        self.start_ms
    }

    pub fn end_ms(&self) -> i64 {
        self.end_ms
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// L'heure de début lisible : « 01:24 », ou « 1:02:10 » au-delà d'une heure.
    pub fn time_label(&self) -> String {
        let total_seconds = self.start_ms.max(0) / 1_000;
        let (total_minutes, seconds) = (
            total_seconds / SECONDS_PER_MINUTE,
            total_seconds % SECONDS_PER_MINUTE,
        );
        let (hours, minutes) = (
            total_minutes / MINUTES_PER_HOUR,
            total_minutes % MINUTES_PER_HOUR,
        );
        if hours > 0 {
            format!("{hours}:{minutes:02}:{seconds:02}")
        } else {
            format!("{minutes:02}:{seconds:02}")
        }
    }

    fn is_emptied(&self) -> bool {
        self.text.is_empty()
    }
}

/// Ce qui empêche d'accepter le texte d'une phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextProblem {
    /// Plus de `MAX_LINES` lignes.
    TooManyLines,
    /// Une ligne de plus de `MAX_LINE_CHARS` caractères.
    LineTooLong,
    /// Un caractère de contrôle (tabulation, caractère invisible…) que le `.srt` ne porte pas.
    ControlCharacter,
}

impl TextProblem {
    /// Le mot que la page reçoit : une liste fermée, jamais un message brut.
    pub fn code(self) -> &'static str {
        match self {
            Self::TooManyLines => "too-many-lines",
            Self::LineTooLong => "line-too-long",
            Self::ControlCharacter => "control-character",
        }
    }
}

/// Le texte refusé d'une phrase, désignée par son rang dans la liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhraseProblem {
    pub index: usize,
    pub problem: TextProblem,
}

/// Pourquoi les textes reçus ne sont pas appliqués.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// Autant de textes que de phrases, ni plus ni moins : on ne change pas le nombre de phrases ici.
    WrongCount,
    /// Un ou plusieurs textes ne respectent pas les règles ; rien n'est appliqué.
    Invalid(Vec<PhraseProblem>),
}

/// Les phrases d'une vidéo en cours de correction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditedCaptions {
    cues: Vec<EditedCue>,
}

impl EditedCaptions {
    /// Les phrases lues dans le `.srt`, dans l'ordre du temps.
    pub fn from_cues(cues: &[Cue]) -> Self {
        let cues = cues
            .iter()
            .map(|cue| EditedCue {
                start_ms: cue.start_ms,
                end_ms: cue.end_ms,
                text: cue.lines.join("\n"),
            })
            .collect();
        Self { cues }
    }

    pub fn cues(&self) -> &[EditedCue] {
        &self.cues
    }

    pub fn is_empty(&self) -> bool {
        self.cues.is_empty()
    }

    /// Les mêmes phrases avec les textes du créateur, un par phrase. Tout ou rien : au moindre texte
    /// refusé, rien n'est appliqué et chaque refus est listé (la page les signale d'un coup).
    pub fn with_texts(&self, texts: &[String]) -> Result<Self, EditError> {
        if texts.len() != self.cues.len() {
            return Err(EditError::WrongCount);
        }
        let mut cues = Vec::with_capacity(texts.len());
        let mut problems = Vec::new();
        for (index, (cue, text)) in self.cues.iter().zip(texts).enumerate() {
            match clean_text(text) {
                Ok(text) => cues.push(EditedCue {
                    text,
                    ..cue.clone()
                }),
                Err(problem) => problems.push(PhraseProblem { index, problem }),
            }
        }
        if problems.is_empty() {
            Ok(Self { cues })
        } else {
            Err(EditError::Invalid(problems))
        }
    }

    /// Les phrases qui restent une fois les phrases vidées retirées.
    pub fn without_emptied(&self) -> Self {
        let cues = self
            .cues
            .iter()
            .filter(|cue| !cue.is_emptied())
            .cloned()
            .collect();
        Self { cues }
    }

    /// Le contenu du `.srt` : au format de US-012, phrases vidées absentes, numéros refaits, heures
    /// reprises telles quelles. Toutes vidées : un texte vide.
    pub fn to_srt(&self) -> String {
        let kept = self.without_emptied();
        let cues = kept
            .cues
            .into_iter()
            .map(|cue| Cue {
                start_ms: cue.start_ms,
                end_ms: cue.end_ms,
                lines: cue.text.split('\n').map(str::to_string).collect(),
            })
            .collect();
        CaptionCues::from_cues(cues).to_srt()
    }
}

/// Pourquoi un « Remplacer » n'est pas appliqué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplaceError {
    /// Rien à chercher.
    EmptySearch,
    /// Le texte cherché et le texte de remplacement sont les mêmes : rien ne changerait.
    SameText,
    /// Un caractère de contrôle (tabulation, caractère invisible…) que le `.srt` ne porte pas.
    ControlCharacter,
    /// Le texte cherché ou le remplacement dépasse `MAX_REPLACE_CHARS` caractères.
    TooLong,
}

impl ReplaceError {
    /// Le mot que la page reçoit : une liste fermée, jamais un message brut.
    pub fn code(self) -> &'static str {
        match self {
            Self::EmptySearch => "empty-search",
            Self::SameText => "same-text",
            Self::ControlCharacter => "control-character",
            Self::TooLong => "too-long",
        }
    }
}

/// Ce que donne « Remplacer » sur les textes affichés par l'éditeur (corrections en cours comprises).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replacement {
    /// Les textes après remplacement, dans le même ordre ; une phrase laissée telle quelle y est intacte.
    pub texts: Vec<String>,
    /// Combien de phrases ont été corrigées.
    pub replaced: usize,
    /// Les phrases qui contiennent le texte cherché mais dépasseraient deux lignes de 42 caractères
    /// une fois remplacées : signalées et laissées telles quelles (leur rang dans la liste).
    pub skipped: Vec<usize>,
}

impl Replacement {
    /// Aucune phrase ne contient le texte cherché.
    pub fn is_nothing_found(&self) -> bool {
        self.replaced == 0 && self.skipped.is_empty()
    }
}

/// Remplace `search` par `replacement` dans tous les textes. Choix : sensible à la casse, sur le texte
/// exact (« dinamique » ne touche pas « Dinamique » ; un mot contenu dans un autre est remplacé aussi),
/// car la spec ne dit rien de plus et c'est la règle la plus prévisible. Les textes sont ceux de l'écran,
/// pas encore enregistrés : un texte déjà trop long y est permis, il ne bloque pas le remplacement
/// des autres phrases.
pub fn replace_everywhere(
    texts: &[String],
    search: &str,
    replacement: &str,
) -> Result<Replacement, ReplaceError> {
    if search.is_empty() {
        return Err(ReplaceError::EmptySearch);
    }
    if search == replacement {
        return Err(ReplaceError::SameText);
    }
    if has_forbidden_control(search) || has_forbidden_control(replacement) {
        return Err(ReplaceError::ControlCharacter);
    }
    if is_too_long(search) || is_too_long(replacement) {
        return Err(ReplaceError::TooLong);
    }
    let mut result = Replacement {
        texts: Vec::with_capacity(texts.len()),
        replaced: 0,
        skipped: Vec::new(),
    };
    for (index, text) in texts.iter().enumerate() {
        let candidate = text.replace(search, replacement);
        let is_changed = candidate != *text;
        if !is_changed {
            result.texts.push(text.clone());
        } else if clean_text(&candidate).is_ok() {
            result.texts.push(candidate);
            result.replaced += 1;
        } else {
            result.texts.push(text.clone());
            result.skipped.push(index);
        }
    }
    Ok(result)
}

fn is_too_long(text: &str) -> bool {
    text.chars().count() > MAX_REPLACE_CHARS
}

fn has_forbidden_control(text: &str) -> bool {
    text.chars()
        .any(|letter| letter.is_control() && !matches!(letter, '\n' | '\r'))
}

/// Le texte rangé : fins de ligne unifiées, espaces de bord ôtés, lignes vides retirées ; vide si
/// le créateur n'a rien laissé (la phrase sera retirée).
fn clean_text(text: &str) -> Result<String, TextProblem> {
    if has_forbidden_control(text) {
        return Err(TextProblem::ControlCharacter);
    }
    let lines: Vec<&str> = text
        .split(['\n', '\r'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() > MAX_LINES {
        return Err(TextProblem::TooManyLines);
    }
    if lines
        .iter()
        .any(|line| line.chars().count() > MAX_LINE_CHARS)
    {
        return Err(TextProblem::LineTooLong);
    }
    Ok(lines.join("\n"))
}
