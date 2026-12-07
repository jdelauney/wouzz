// La version sous-titrée, de bout en bout (US-013, T41) : une vraie petite vidéo fabriquée par
// l'encodeur de l'enregistrement (moitié haute rouge, moitié basse bleue, une seconde de son), son `.srt`
// enregistré comme le Bloc-notes, puis la version créée et relue. Aucun accès réseau, aucune donnée réelle.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use wouzz_lib::features::captions::infrastructure::subtitled_video::{
    SubtitledControl, SubtitledError, create_subtitled_video, create_subtitled_video_with,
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

/// Les fichiers du dossier, cachés ou non : un `.part` oublié se verrait ici.
fn file_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("dossier")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

#[test]
fn unreadable_or_empty_srt_is_refused_with_a_clear_message_and_no_file() {
    let folder = TestFolder::new("srt-illisible");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);
    let before = file_names(&folder.0);

    for content in ["", "\r\n\r\n", "du texte sans horodatage", "1\r\nvoila\r\n"] {
        write_srt(&video, content);
        let refused = create_subtitled_video(&video).expect_err("refusé");
        assert_eq!(refused, SubtitledError::NoCaptions);
        let message = refused.message();
        assert!(!message.contains(".part") && !message.contains("\\") && !message.contains("0x"));
    }

    let mut expected = before;
    expected.push("Tuto.srt".to_string());
    assert_eq!(file_names(&folder.0), expected, "ni version ni .part");
}

#[test]
fn cancelled_creation_removes_the_part_file_and_leaves_the_original_intact() {
    let folder = TestFolder::new("annule");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);
    write_srt(&video, SRT);
    let original_bytes = fs::read(&video).expect("original lu");
    let before = file_names(&folder.0);
    let cancel = Arc::new(AtomicBool::new(false));
    let (raised, seen) = (Arc::clone(&cancel), Arc::new(Mutex::new(Vec::new())));
    let sink = Arc::clone(&seen);
    // Le créateur annule dès que l'avancement dépasse 30 %.
    let progress = Box::new(move |percent: u8| {
        sink.lock().expect("avancement").push(percent);
        if percent >= 30 {
            raised.store(true, Ordering::Relaxed);
        }
    });

    let result = create_subtitled_video_with(&video, SubtitledControl { cancel, progress });

    assert_eq!(result, Err(SubtitledError::Cancelled));
    assert_eq!(file_names(&folder.0), before, "aucun .part ni version");
    assert_eq!(fs::read(&video).expect("original relu"), original_bytes);
    let seen = seen.lock().expect("avancement");
    assert!(
        seen.windows(2).all(|pair| pair[0] <= pair[1]),
        "monte seulement : {seen:?}"
    );
    assert!(
        seen.iter().any(|percent| *percent >= 30),
        "a atteint 30 % : {seen:?}"
    );
}

#[test]
fn progress_reaches_the_end_of_a_normal_creation() {
    let folder = TestFolder::new("avancement");
    let video = folder.0.join("Tuto.mp4");
    make_video(&video);
    write_srt(&video, SRT);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let progress = Box::new(move |percent: u8| sink.lock().expect("avancement").push(percent));
    let control = SubtitledControl {
        cancel: Arc::new(AtomicBool::new(false)),
        progress,
    };

    create_subtitled_video_with(&video, control).expect("version créée");

    let seen = seen.lock().expect("avancement");
    assert!(
        seen.iter().any(|percent| *percent >= 80),
        "avancement : {seen:?}"
    );
    assert!(seen.iter().all(|percent| *percent <= 99));
}

/// Mesure, pas une vérification : combien de temps prend le réencodage d'une vidéo en 1080p. Lancé à la
/// demande (`--ignored --nocapture`).
#[test]
#[ignore = "mesure de durée, lancée à la main"]
fn measure_the_reencoding_time_of_a_1080p_video() {
    const FULL_WIDTH: u32 = 1920;
    const FULL_HEIGHT: u32 = 1080;
    const SECONDS: i64 = 15;
    let folder = TestFolder::new("mesure");
    let video = folder.0.join("Long.mp4");
    let size = VideoSize {
        width: FULL_WIDTH,
        height: FULL_HEIGHT,
    };
    let mut encoder = create_encoder(&video, size, true).expect("encodeur");
    let sound: Vec<u8> = (0..3_200).flat_map(|_| 1_000i16.to_le_bytes()).collect();
    for index in 0..SECONDS * 30 {
        // Une image qui change à chaque fois, pour que l'encodeur travaille comme sur un écran vivant.
        let shade = (index % 200) as u8;
        let image: Vec<u8> = (0..FULL_WIDTH * FULL_HEIGHT)
            .flat_map(|pixel| [shade, (pixel % 251) as u8, (pixel / 1000 % 256) as u8, 255])
            .collect();
        encoder
            .send_frame_buffer(&image, index * FRAME_TICKS)
            .expect("image");
        encoder.send_audio_buffer(&sound, 0).expect("son");
    }
    encoder.finish().expect("vidéo finalisée");
    write_srt(
        &video,
        "1\r\n00:00:02,000 --> 00:00:10,000\r\nUne réplique de test\r\n\r\n",
    );

    let started = Instant::now();
    create_subtitled_video(&video).expect("version créée");

    println!(
        "MESURE : {SECONDS} s de vidéo 1080p réencodées en {:.1} s",
        started.elapsed().as_secs_f64()
    );
}
