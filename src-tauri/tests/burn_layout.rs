// La lecture d'un `.srt` et la mise en page des répliques dans l'image (US-013, T41). Règles pures :
// aucune vidéo, aucune police. La largeur d'un texte est une doublure (28 px par lettre pour un texte
// de 54 px, soit 0,52 de sa hauteur).

use wouzz_lib::features::camera::domain::bubble_trace::{BubbleTrace, ImageRect};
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

fn bubble_at(x: u32, y: u32) -> ImageRect {
    ImageRect {
        x,
        y,
        width: 200,
        height: 200,
    }
}

fn two_lines() -> Vec<String> {
    lines(&["Bonjour à tous", "et bienvenue"])
}

#[test]
fn band_goes_just_above_the_bubble_at_the_instant_of_the_cue() {
    // La bulle est à droite du bandeau pendant 1 min (rien ne gêne), puis glissée sous lui : la
    // réplique passe au-dessus d'elle ; une fois la bulle partie, elle redescend.
    let layout = BurnLayout::new(WIDTH, HEIGHT);
    let mut trace = BubbleTrace::default();
    trace.note(0, Some(bubble_at(1500, 800)));
    trace.note(60_000, Some(bubble_at(900, 800)));
    trace.note(90_000, None);
    let place = |millisecond| {
        layout
            .place_avoiding(&two_lines(), &measure, trace.at(millisecond))
            .expect("réplique")
    };

    let normal = layout.place(&two_lines(), &measure).expect("réplique");
    let (aside, above, gone) = (place(30_000), place(70_000), place(95_000));

    assert_eq!(aside.band, normal.band, "bulle à côté : en bas");
    let band = above.band;
    assert!(band.y + band.height <= 800, "au-dessus de la bulle");
    assert!(
        800 - (band.y + band.height) <= HEIGHT / 20,
        "juste au-dessus"
    );
    assert_eq!(band.x, normal.band.x, "toujours centrée");
    assert!(band.x + band.width <= WIDTH);
    assert_eq!(gone.band, normal.band, "bulle partie : en bas");
}

#[test]
fn a_bubble_outside_the_image_is_ignored() {
    // Bulle sur un autre écran : la conversion la dit absente, les sous-titres restent en bas.
    use wouzz_lib::features::camera::domain::bubble_placement::BubblePlace;
    use wouzz_lib::features::camera::domain::bubble_trace::{DesktopView, to_image};
    let screen = DesktopView {
        left: 0,
        top: 0,
        width: 1920,
        height: 1080,
    };
    let elsewhere = BubblePlace {
        x: 2100,
        y: 800,
        diameter: 200,
    };
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    let bubble = to_image(Some(elsewhere), screen, (WIDTH, HEIGHT));
    let placed = layout
        .place_avoiding(&two_lines(), &measure, bubble)
        .expect("réplique");

    assert_eq!(bubble, None);
    assert_eq!(
        placed.band,
        layout.place(&two_lines(), &measure).expect("réplique").band
    );
}

#[test]
fn a_bubble_at_the_top_leaves_the_captions_at_the_bottom() {
    let layout = BurnLayout::new(WIDTH, HEIGHT);

    let placed = layout
        .place_avoiding(&two_lines(), &measure, Some(bubble_at(1500, 24)))
        .expect("réplique");

    assert_eq!(
        placed.band,
        layout.place(&two_lines(), &measure).expect("réplique").band
    );
    assert!(placed.band.y > HEIGHT / 2);
}

#[test]
fn a_huge_bubble_never_pushes_the_band_out_of_the_image() {
    let layout = BurnLayout::new(WIDTH, HEIGHT);
    let covering = ImageRect {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
    };

    let placed = layout
        .place_avoiding(&two_lines(), &measure, Some(covering))
        .expect("réplique");

    assert!(placed.band.y + placed.band.height <= HEIGHT);
}

#[test]
fn a_bubble_covering_the_image_leaves_the_captions_at_the_bottom() {
    // Pas de place au-dessus d'une bulle qui couvre tout : le bandeau reste à sa place habituelle, en bas.
    let layout = BurnLayout::new(WIDTH, HEIGHT);
    let covering = ImageRect {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
    };

    let placed = layout
        .place_avoiding(&two_lines(), &measure, Some(covering))
        .expect("réplique");

    assert_eq!(
        placed.band,
        layout.place(&two_lines(), &measure).expect("réplique").band
    );
    assert!(placed.band.y > HEIGHT / 2, "en bas");
}
