// La lecture d'un `.srt` et la mise en page des répliques dans l'image (US-013, T41). Règles pures :
// aucune vidéo, aucune police. La largeur d'un texte est une doublure (28 px par lettre pour un texte
// de 54 px, soit 0,52 de sa hauteur).

use wouzz_lib::features::captions::domain::burn_layout::{BurnLayout, MAX_BURNED_LINES};
use wouzz_lib::features::captions::domain::srt_reader::{SrtReader, cue_index_at};
use wouzz_lib::features::captions::domain::subtitled_name::SubtitledName;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const LETTER_PX: u32 = 28;

fn measure(text: &str) -> u32 {
    text.chars().count() as u32 * LETTER_PX
}

fn lines(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

#[test]
fn srt_saved_by_notepad_is_read() {
    // Bloc-notes : BOM UTF-8, fins de ligne Windows, un mot corrigé à la main.
    let text = "\u{feff}1\r\n00:00:01,000 --> 00:00:03,500\r\nBonjour à tous\r\n\r\n\
                2\r\n00:01:12,000 --> 00:01:14,250\r\nPremière ligne\r\nSeconde ligne\r\n";
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(text.trim_start_matches('\u{feff}').as_bytes());

    let cues = SrtReader::read_bytes(&bytes);

    assert_eq!(cues.len(), 2);
    assert_eq!(cues[0].lines, lines(&["Bonjour à tous"]));
    assert_eq!((cues[1].start_ms, cues[1].end_ms), (72_000, 74_250));
    assert_eq!(cues[1].lines, lines(&["Première ligne", "Seconde ligne"]));
}

#[test]
fn srt_in_utf16_and_without_numbers_is_read() {
    let text = "00:00:00.500 --> 00:00:02.000\nSans numéro\n";
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }

    let cues = SrtReader::read_bytes(&bytes);

    assert_eq!(cues.len(), 1);
    assert_eq!((cues[0].start_ms, cues[0].end_ms), (500, 2_000));
    assert_eq!(cues[0].lines, lines(&["Sans numéro"]));
}

#[test]
fn unreadable_blocks_are_skipped_and_an_empty_file_gives_no_cue() {
    let text = "1\n00:00:05,000 --> 00:00:04,000\nFin avant le début\n\nn'importe quoi\n\n\
                3\n00:00:06,000 --> 00:00:07,000\nLisible\n";

    let cues = SrtReader::read_text(text);

    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].lines, lines(&["Lisible"]));
    assert!(SrtReader::read_bytes(b"").is_empty());
}

#[test]
fn cues_are_sorted_and_found_at_the_right_instants() {
    let text = "2\n00:01:12,000 --> 00:01:14,000\nB\n\n1\n00:00:01,000 --> 00:00:02,000\nA\n";
    let cues = SrtReader::read_text(text);

    assert_eq!(cues[0].lines, lines(&["A"]));
    assert_eq!(cue_index_at(&cues, 999), None);
    assert_eq!(cue_index_at(&cues, 1_000), Some(0));
    assert_eq!(cue_index_at(&cues, 1_999), Some(0));
    assert_eq!(cue_index_at(&cues, 2_000), None);
    assert_eq!(cue_index_at(&cues, 72_000), Some(1));
    assert_eq!(cue_index_at(&cues, 74_000), None);
}

#[test]
fn band_is_at_the_bottom_centered_and_the_text_is_a_twentieth_of_the_image() {
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    let placement = layout
        .place(&lines(&["Bonjour à tous", "et bienvenue"]), &measure)
        .expect("une réplique");

    assert_eq!(placement.text_px, HEIGHT / 20);
    let band = placement.band;
    assert!((band.x * 2 + band.width).abs_diff(WIDTH) <= 1, "centré");
    assert!(band.y > HEIGHT / 2, "en bas");
    assert!(band.y + band.height <= HEIGHT, "dans l'image");
    assert_eq!(placement.lines, lines(&["Bonjour à tous", "et bienvenue"]));
}

#[test]
fn a_very_long_text_stays_in_three_lines_inside_the_image() {
    let long = "mot ".repeat(200);
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    let placement = layout
        .place(&lines(&[long.trim()]), &measure)
        .expect("une réplique");

    assert_eq!(placement.lines.len(), MAX_BURNED_LINES);
    assert!(
        placement
            .lines
            .last()
            .is_some_and(|line| line.ends_with('…'))
    );
    assert!(
        placement
            .lines
            .iter()
            .all(|line| measure(line) <= WIDTH * 9 / 10)
    );
    let band = placement.band;
    assert!(band.x + band.width <= WIDTH && band.y + band.height <= HEIGHT);
}

#[test]
fn a_word_wider_than_the_image_is_cut_instead_of_overflowing() {
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    let placement = layout
        .place(&lines(&[&"x".repeat(150)]), &measure)
        .expect("une réplique");

    assert!(
        placement
            .lines
            .iter()
            .all(|line| measure(line) <= WIDTH * 9 / 10)
    );
    assert!(placement.band.width <= WIDTH);
}

#[test]
fn a_cue_without_text_is_not_placed() {
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    assert!(layout.place(&lines(&["   "]), &measure).is_none());
}

#[test]
fn subtitled_name_never_overwrites() {
    let taken =
        |name: &str| ["Tuto (sous-titres).mp4", "Tuto (sous-titres) (2).mp4"].contains(&name);

    assert_eq!(
        SubtitledName::free_name("Tuto", &|_| false),
        "Tuto (sous-titres).mp4"
    );
    assert_eq!(
        SubtitledName::free_name("Tuto", &taken),
        "Tuto (sous-titres) (3).mp4"
    );
}
