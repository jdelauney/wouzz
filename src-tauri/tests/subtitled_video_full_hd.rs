// La version sous-titrée d'une vidéo en 1080p (US-013, relecture de l'US) : elle garde 1920×1080.
// Dans son propre fichier de test : chaque fichier de `tests/` est un processus à part, donc aucun
// autre test ne crée d'encodeur en même temps (Media Foundation refuse parfois un second encodeur
// lancé en parallèle). Aucune donnée réelle, aucun accès réseau.

use std::fs;
use std::path::{Path, PathBuf};

use wouzz_lib::features::captions::infrastructure::subtitled_video::create_subtitled_video;
use wouzz_lib::features::captions::infrastructure::video_reader::VideoReader;
use wouzz_lib::features::recording::domain::video_format::VideoSize;
use wouzz_lib::features::recording::infrastructure::video_encoding::create_encoder;

const FULL_WIDTH: u32 = 1920;
const FULL_HEIGHT: u32 = 1080;
/// 30 images par seconde, en centaines de nanosecondes.
const FRAME_TICKS: i64 = 333_333;
/// La réplique : la vidéo dure quelques images.
const SRT: &str = "1\r\n00:00:00,050 --> 00:00:00,150\r\nBonjour à tous\r\n\r\n";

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

/// Une vidéo 1080p de quelques images, sans son : assez pour voir la définition réellement lue.
fn make_full_hd_video(path: &Path) {
    let size = VideoSize {
        width: FULL_WIDTH,
        height: FULL_HEIGHT,
    };
    let mut encoder = create_encoder(path, size, false).expect("encodeur");
    let image: Vec<u8> = (0..FULL_WIDTH * FULL_HEIGHT)
        .flat_map(|_| [60u8, 120, 200, 255])
        .collect();
    for index in 0..6 {
        encoder
            .send_frame_buffer(&image, index * FRAME_TICKS)
            .expect("image");
    }
    encoder.finish().expect("vidéo finalisée");
}

/// Le `.srt` comme le Bloc-notes l'écrit : BOM UTF-8 et fins de ligne Windows.
fn write_srt(video: &Path, text: &str) {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(text.as_bytes());
    fs::write(video.with_extension("srt"), bytes).expect(".srt écrit");
}

/// La définition lue dans la vidéo (le décodeur ne rend que la taille, pas les images).
fn size_of(path: &Path) -> VideoSize {
    VideoReader::open(path).expect("vidéo lisible").size
}

#[test]
fn full_hd_version_keeps_1920_by_1080() {
    let folder = TestFolder::new("full-hd");
    let video = folder.0.join("HD.mp4");
    make_full_hd_video(&video);
    write_srt(&video, SRT);

    let created = create_subtitled_video(&video).expect("version créée");

    let expected = VideoSize {
        width: FULL_WIDTH,
        height: FULL_HEIGHT,
    };
    assert_eq!(size_of(&video), expected, "définition lue dans l'original");
    assert_eq!(size_of(&created), expected, "la version fait 1920×1080");
}
