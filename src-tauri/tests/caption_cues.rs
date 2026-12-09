// US-012 (domaine pur) : des segments de parole aux répliques et au texte `.srt`. Aucun modèle ni
// whisper : seulement le découpage (2 lignes de 42 caractères, 1 à 7 s, sans chevauchement).

use wouzz_lib::features::captions::domain::caption_cues::{
    CaptionCues, MAX_CUE_MS, MAX_LINE_CHARS, MAX_LINES, MIN_CUE_MS, Segment, TokenTiming,
    format_timestamp, speech_start_ms,
};

fn segment(start_ms: i64, end_ms: i64, text: &str) -> Segment {
    Segment {
        start_ms,
        end_ms,
        text: text.to_string(),
    }
}

/// 120 caractères exactement, en mots de longueur courante.
fn phrase_of_120_chars() -> String {
    let text = "Pour insérer un tableau croisé dynamique il faut d'abord sélectionner les données et ouvrir l'onglet Insertion du ruban.";
    assert_eq!(text.chars().count(), 120);
    text.to_string()
}

fn assert_readable(cues: &CaptionCues) {
    for cue in cues.cues() {
        assert!((1..=MAX_LINES).contains(&cue.lines.len()));
        for line in &cue.lines {
            assert!(
                line.chars().count() <= MAX_LINE_CHARS,
                "ligne trop longue : {line}"
            );
        }
    }
}

// Phrase de 120 caractères : coupée en répliques de deux lignes au plus
#[test]
fn a_120_characters_sentence_is_cut_in_cues_of_two_lines_at_most() {
    let cues = CaptionCues::from_segments(&[segment(0, 8_000, &phrase_of_120_chars())]);

    assert!(cues.cues().len() >= 2);
    assert_readable(&cues);
    let words: Vec<String> = cues
        .cues()
        .iter()
        .flat_map(|cue| cue.lines.iter())
        .flat_map(|line| line.split(' ').map(str::to_string))
        .collect();
    assert_eq!(words.join(" "), phrase_of_120_chars());
}

// Une réplique de 0,3 s est allongée à 1 s, une de 15 s est ramenée à 7 s
#[test]
fn durations_are_kept_between_one_and_seven_seconds() {
    let cues = CaptionCues::from_segments(&[
        segment(1_000, 1_300, "Bonjour"),
        segment(20_000, 35_000, "Une longue explication"),
    ]);

    let [short, long] = cues.cues() else {
        panic!("deux répliques attendues");
    };
    assert_eq!(short.end_ms - short.start_ms, MIN_CUE_MS);
    assert_eq!(long.end_ms - long.start_ms, MAX_CUE_MS);
}

// Une réplique trop courte ne mord jamais sur la suivante
#[test]
fn cues_never_overlap_even_when_the_next_one_starts_soon() {
    let cues = CaptionCues::from_segments(&[
        segment(0, 200, "Un"),
        segment(500, 700, "Deux"),
        segment(600, 5_000, "Trois"),
    ]);

    for pair in cues.cues().windows(2) {
        assert!(
            pair[0].end_ms <= pair[1].start_ms,
            "chevauchement : {pair:?}"
        );
        assert!(pair[0].start_ms < pair[0].end_ms);
    }
}

// Les temps de whisper sont repris tels quels (réplique de 1 min 12)
#[test]
fn the_times_of_the_transcriber_are_kept() {
    let cues = CaptionCues::from_segments(&[segment(
        72_400,
        75_900,
        "On insère un tableau croisé dynamique.",
    )]);

    let cue = &cues.cues()[0];
    assert_eq!((cue.start_ms, cue.end_ms), (72_400, 75_900));
    assert!(cues.to_srt().contains("00:01:12,400 --> 00:01:15,900"));
}

// Format du fichier : numéros, `HH:MM:SS,mmm`, lignes, ligne vide
#[test]
fn srt_text_has_numbers_timestamps_lines_and_blank_separators() {
    let cues = CaptionCues::from_segments(&[
        segment(0, 2_500, "Bonjour"),
        segment(3_600_000 + 61_005, 3_600_000 + 64_000, "Suite"),
    ]);

    assert_eq!(
        cues.to_srt(),
        "1\n00:00:00,000 --> 00:00:02,500\nBonjour\n\n\
         2\n01:01:01,005 --> 01:01:04,000\nSuite\n\n"
    );
}

#[test]
fn timestamps_are_zero_padded_and_never_negative() {
    assert_eq!(format_timestamp(0), "00:00:00,000");
    assert_eq!(format_timestamp(-5), "00:00:00,000");
    assert_eq!(format_timestamp(3_723_456), "01:02:03,456");
}

// Un mot plus long qu'une ligne est coupé, jamais dépassé
#[test]
fn a_word_longer_than_a_line_is_split() {
    let long_word = "a".repeat(100);
    let cues = CaptionCues::from_segments(&[segment(0, 4_000, &long_word)]);

    assert_readable(&cues);
}

// Aucune parole : aucune réplique
#[test]
fn blank_segments_give_no_cue() {
    let cues = CaptionCues::from_segments(&[segment(0, 1_000, "   "), segment(1_000, 2_000, "")]);

    assert!(cues.is_empty());
    assert_eq!(cues.to_srt(), "");
}

fn token(text: &str, dtw_ms: i64) -> TokenTiming {
    TokenTiming {
        text: text.to_string(),
        dtw_ms,
    }
}

#[test]
fn the_start_is_the_first_dated_word() {
    let tokens = [token(" Bonjour", 1_450), token(" tout", 1_900)];
    assert_eq!(speech_start_ms(0, 4_000, &tokens), 1_450);
}

#[test]
fn special_tokens_and_lone_punctuation_are_ignored() {
    let tokens = [
        token("[_BEG_]", 0),
        token("<|fr|>", 100),
        token(" ,", 200),
        token(" Alors", 5_100),
    ];
    assert_eq!(speech_start_ms(3_000, 8_000, &tokens), 5_100);
}

#[test]
fn an_undated_word_is_skipped_then_the_segment_start_is_the_fallback() {
    assert_eq!(
        speech_start_ms(
            3_000,
            8_000,
            &[token(" Alors", -10), token(" voici", 5_200)]
        ),
        5_200
    );
    assert_eq!(speech_start_ms(3_000, 8_000, &[token("[_BEG_]", 0)]), 3_000);
    assert_eq!(speech_start_ms(3_000, 8_000, &[]), 3_000);
}

#[test]
fn the_start_never_goes_past_the_segment_end() {
    assert_eq!(
        speech_start_ms(1_000, 2_000, &[token(" tard", 9_000)]),
        2_000
    );
}
