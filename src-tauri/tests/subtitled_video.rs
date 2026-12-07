// La version sous-titrée, de bout en bout (US-013, T41) : une vraie petite vidéo fabriquée par
// l'encodeur de l'enregistrement (moitié haute rouge, moitié basse bleue, une seconde de son), son `.srt`
// enregistré comme le Bloc-notes, puis la version créée et relue. Aucun accès réseau, aucune donnée réelle.
// Ce fichier couvre la création, le nom, l'original intact, le sens de l'image et le nettoyage ; l'annulation,
// l'avancement et les `.srt` illisibles sont dans `subtitled_video_cancel.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use wouzz_lib::features::captions::infrastructure::subtitled_video::{
    SubtitledError, clean_leftover_parts, create_subtitled_video,
};
use wouzz_lib::features::captions::infrastructure::video_reader::{Decoded, VideoReader};
use wouzz_lib::features::recording::domain::video_format::VideoSize;
use wouzz_lib::features::recording::infrastructure::video_encoding::create_encoder;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;
const FRAMES: i64 = 30;
/// 30 images par seconde, en centaines de nanosecondes.
const FRAME_TICKS: i64 = 333_333;
const TICKS_PER_SECOND: i64 = 10_000_000;
/// 1/30 s de son stéréo 48 kHz : 1 600 trames, 3 200 échantillons.
const SOUND_SAMPLES: usize = 3_200;
/// La réplique : de 0,3 s à 0,7 s ; la vidéo dure une seconde.
const SRT: &str = "1\r\n00:00:00,300 --> 00:00:00,700\r\nBonjour à tous\r\n\r\n";

struct TestFolder(PathBuf);

impl TestFolder {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("wouzz-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("dossier de test");
        Self(folder)
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Une image de l'encodeur : ligne du bas d'abord ; bas bleu sombre, haut rouge.
fn test_image() -> Vec<u8> {
    let mut image = Vec::new();
    for row in 0..HEIGHT {
        let is_bottom_half = row < HEIGHT / 2;
        let pixel = if is_bottom_half {
            [120, 40, 40, 255]
        } else {
            [30, 30, 200, 255]
        };
        for _ in 0..WIDTH {
            image.extend_from_slice(&pixel);
        }
    }
    image
}

fn make_video(path: &Path) {
    let size = VideoSize {
        width: WIDTH,
        height: HEIGHT,
    };
    let mut encoder = create_encoder(path, size, true).expect("encodeur");
    let sound: Vec<u8> = (0..SOUND_SAMPLES)
        .flat_map(|_| 1_000i16.to_le_bytes())
        .collect();
    for index in 0..FRAMES {
        encoder
            .send_frame_buffer(&test_image(), index * FRAME_TICKS)
            .expect("image");
        encoder.send_audio_buffer(&sound, 0).expect("son");
    }
    encoder.finish().expect("vidéo finalisée");
}

/// Le `.srt` comme le Bloc-notes l'écrit : BOM UTF-8 et fins de ligne Windows.
fn write_srt(video: &Path, text: &str) {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(text.as_bytes());
    fs::write(video.with_extension("srt"), bytes).expect(".srt écrit");
}

struct Read {
    images: Vec<(i64, Vec<u8>)>,
    sound_bytes: usize,
    size: VideoSize,
}

fn read_back(path: &Path) -> Read {
    let mut reader = VideoReader::open(path).expect("vidéo lisible");
    let (mut images, mut sound_bytes) = (Vec::new(), 0);
    while let Some(decoded) = reader.read_next().expect("lecture") {
        match decoded {
            Decoded::Image { timestamp, pixels } => images.push((timestamp, pixels)),
            Decoded::Sound(bytes) => sound_bytes += bytes.len(),
        }
    }
    Read {
        images,
        sound_bytes,
        size: reader.size,
    }
}

/// Le pixel (b, g, r) à la colonne `x` et à la ligne `y` comptée depuis le haut.
fn pixel(pixels: &[u8], x: u32, y: u32) -> (u8, u8, u8) {
    let at = (((HEIGHT - 1 - y) * WIDTH + x) * 4) as usize;
    (pixels[at], pixels[at + 1], pixels[at + 2])
}

/// Vrai si du blanc (texte) apparaît dans la zone où se pose le bandeau.
fn has_text(pixels: &[u8]) -> bool {
    (HEIGHT - 70..HEIGHT - 10)
        .flat_map(|y| (WIDTH / 4..WIDTH * 3 / 4).map(move |x| (x, y)))
        .any(|(x, y)| {
            let (b, g, r) = pixel(pixels, x, y);
            b >= 200 && g >= 200 && r >= 200
        })
}

fn image_near(read: &Read, seconds: f64) -> &[u8] {
    let wanted = (seconds * TICKS_PER_SECOND as f64) as i64;
    let (_, pixels) = read
        .images
        .iter()
        .min_by_key(|(timestamp, _)| (timestamp - wanted).abs())
        .expect("une image");
    pixels
}

#[test]
fn subtitled_version_keeps_the_video_and_shows_the_cue_at_its_instants() {
    let folder = TestFolder::new("sous-titres");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);
    write_srt(&video, SRT);
    let original_bytes = fs::read(&video).expect("original lu");

    let created = create_subtitled_video(&video).expect("version créée");

    assert_eq!(created, folder.0.join("Tuto (sous-titres).mp4"));
    assert_eq!(
        fs::read(&video).expect("original relu"),
        original_bytes,
        "original intact"
    );
    let leftovers: Vec<_> = fs::read_dir(&folder.0)
        .expect("dossier")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".part"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "aucun fichier de travail : {leftovers:?}"
    );

    let original = read_back(&video);
    let subtitled = read_back(&created);
    assert_eq!(subtitled.size, original.size, "même définition");
    assert!(
        subtitled.images.len().abs_diff(original.images.len()) <= 1,
        "mêmes images"
    );
    assert!(
        subtitled.sound_bytes * 10 >= original.sound_bytes * 9,
        "même son : {} contre {} octets",
        subtitled.sound_bytes,
        original.sound_bytes
    );
    assert!(
        !has_text(image_near(&subtitled, 0.1)),
        "pas de texte avant la réplique"
    );
    assert!(
        has_text(image_near(&subtitled, 0.5)),
        "texte pendant la réplique"
    );
    assert!(
        !has_text(image_near(&subtitled, 0.9)),
        "plus de texte après la réplique"
    );
    assert!(
        !has_text(image_near(&original, 0.5)),
        "l'original n'a pas de texte"
    );
}

#[test]
fn image_keeps_its_orientation() {
    let folder = TestFolder::new("sens");
    let video = folder.0.join("Sens.mp4");
    make_video(&video);
    write_srt(&video, SRT);

    let created = create_subtitled_video(&video).expect("version créée");

    // L'original d'abord : sa lecture doit rendre l'image dans le sens où l'encodeur l'a reçue (sinon
    // une double inversion cacherait l'erreur dans la version créée).
    for path in [&video, &created] {
        let frame = read_back(path);
        let pixels = image_near(&frame, 0.9);
        let (_, _, top_red) = pixel(pixels, WIDTH / 2, 5);
        let (bottom_blue, _, bottom_red) = pixel(pixels, WIDTH / 2, HEIGHT - 3);
        assert!(top_red > 140, "le haut est rouge : {path:?}");
        assert!(bottom_blue > bottom_red + 40, "le bas est bleu : {path:?}");
    }
}

#[test]
fn existing_version_is_never_overwritten() {
    let folder = TestFolder::new("nom-pris");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);
    write_srt(&video, SRT);
    let taken = folder.0.join("Tuto (sous-titres).mp4");
    fs::write(&taken, b"ancienne version").expect("fichier existant");

    let created = create_subtitled_video(&video).expect("version créée");

    assert_eq!(created, folder.0.join("Tuto (sous-titres) (2).mp4"));
    assert_eq!(fs::read(&taken).expect("relu"), b"ancienne version");
}

#[test]
fn without_a_readable_srt_nothing_is_created() {
    let folder = TestFolder::new("sans-srt");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);

    assert_eq!(
        create_subtitled_video(&video),
        Err(SubtitledError::NoCaptions)
    );
    write_srt(&video, "rien de lisible");
    assert_eq!(
        create_subtitled_video(&video),
        Err(SubtitledError::NoCaptions)
    );

    let files = fs::read_dir(&folder.0).expect("dossier").count();
    assert_eq!(files, 2, "seulement la vidéo et son .srt");
}

#[test]
fn leftover_parts_of_interrupted_creations_are_removed_at_launch() {
    let folder = TestFolder::new("restes");
    let removed = [
        ".Tuto (sous-titres).mp4.part",
        ".Tuto (sous-titres) (2).mp4.part",
    ];
    let kept = [
        "Tuto (sous-titres).mp4.part",
        ".Tuto (sous-titres).mp4",
        ".Autre.mp4.part",
        ".Tuto.mp4.part",
        ".Tuto (sous-titres) (x).mp4.part",
    ];
    for name in removed.iter().chain(kept.iter()) {
        fs::write(folder.0.join(name), b"partiel").expect("fichier de travail");
    }
    let nested = folder.0.join("sous");
    fs::create_dir(&nested).expect("sous-dossier");
    fs::write(nested.join(removed[0]), b"partiel").expect("fichier imbriqué");

    clean_leftover_parts(&folder.0);

    for name in removed {
        assert!(!folder.0.join(name).exists(), "effacé : {name}");
    }
    for name in kept {
        assert!(folder.0.join(name).exists(), "conservé : {name}");
    }
    assert!(nested.join(removed[0]).exists(), "non récursif");
}
