// La version sous-titrée d'une vidéo à cadence variable (US-013) : les images arrivent à 0, 40, 500,
// 2 000 et 3 000 ms, pas à pas réguliers. La réplique (2,0 s à 2,5 s) doit apparaître exactement sur les
// images de cet intervalle dans la version créée, relue image par image. Aucun accès réseau, aucune donnée réelle.

use std::fs;
use std::path::{Path, PathBuf};

use wouzz_lib::features::captions::infrastructure::subtitled_video::create_subtitled_video;
use wouzz_lib::features::captions::infrastructure::video_reader::{Decoded, VideoReader};
use wouzz_lib::features::recording::domain::video_format::VideoSize;
use wouzz_lib::features::recording::infrastructure::video_encoding::create_encoder;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;
/// Instants des images, en millisecondes : cadence variable, sans régularité.
const FRAMES_MS: [i64; 5] = [0, 40, 500, 2_000, 3_000];
/// La réplique : de 2,0 s à 2,5 s.
const SRT: &str = "1\r\n00:00:02,000 --> 00:00:02,500\r\nBonjour à tous\r\n\r\n";
/// En centaines de nanosecondes.
const TICKS_PER_MILLISECOND: i64 = 10_000;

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
        let pixel = if row < HEIGHT / 2 {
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
    let mut encoder = create_encoder(path, size, false).expect("encodeur");
    let image = test_image();
    for ms in FRAMES_MS {
        encoder
            .send_frame_buffer(&image, ms * TICKS_PER_MILLISECOND)
            .expect("image");
    }
    encoder.finish().expect("vidéo finalisée");
}

/// Le `.srt` comme le Bloc-notes l'écrit : BOM UTF-8 et fins de ligne Windows.
fn write_srt(video: &Path) {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(SRT.as_bytes());
    fs::write(video.with_extension("srt"), bytes).expect(".srt écrit");
}

/// Vrai si du blanc (texte) apparaît dans la zone où se pose le bandeau.
fn has_text(pixels: &[u8]) -> bool {
    (HEIGHT - 70..HEIGHT - 10)
        .flat_map(|y| (WIDTH / 4..WIDTH * 3 / 4).map(move |x| (x, y)))
        .any(|(x, y)| {
            let at = (((HEIGHT - 1 - y) * WIDTH + x) * 4) as usize;
            let (b, g, r) = (pixels[at], pixels[at + 1], pixels[at + 2]);
            b >= 200 && g >= 200 && r >= 200
        })
}

/// Pour chaque image de la version créée : son instant en millisecondes, et si le texte y est.
fn text_timeline(path: &Path) -> Vec<(i64, bool)> {
    let mut reader = VideoReader::open(path).expect("vidéo lisible");
    let mut timeline = Vec::new();
    while let Some(decoded) = reader.read_next().expect("lecture") {
        if let Decoded::Image { timestamp, pixels } = decoded {
            timeline.push((timestamp / TICKS_PER_MILLISECOND, has_text(&pixels)));
        }
    }
    timeline
}

#[test]
fn cue_appears_on_the_frames_of_its_own_interval_with_a_variable_cadence() {
    let folder = TestFolder::new("cadence");
    let video = folder.0.join("Cadence.mp4");
    make_video(&video);
    write_srt(&video);

    let created = create_subtitled_video(&video).expect("version créée");

    let shown: Vec<i64> = text_timeline(&created)
        .into_iter()
        .filter(|(_, has)| *has)
        .map(|(ms, _)| ms)
        .collect();
    assert!(!shown.is_empty(), "la réplique apparaît");
    assert!(
        shown.iter().all(|ms| (2_000..2_500).contains(ms)),
        "la réplique reste dans son intervalle, trouvée à {shown:?}"
    );
    assert_eq!(shown.first(), Some(&2_000), "elle commence à 2,0 s");
}
