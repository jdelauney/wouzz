// US-033 (audit S5) : le `.srt` lu est limité à 2 Mo (refusé au-delà), et « Chercher » / « Remplacer par »
// à 84 caractères. Le vrai disque (dossier temporaire), aucune fenêtre.

mod common;

use std::fs;
use std::path::PathBuf;

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_edit::{ReplaceError, replace_everywhere};
use wouzz_lib::features::captions::infrastructure::srt_file::{
    MAX_SRT_BYTES, SrtFile, SrtFileError,
};
use wouzz_lib::features::captions::infrastructure::subtitled_video::{
    SubtitledError, create_subtitled_video,
};

/// Une réplique valide, suivie de espaces jusqu'à `size` octets.
const CUE: &str = "1\r\n00:00:00,300 --> 00:00:00,700\r\nBonjour à tous\r\n\r\n";

fn srt_of_size(folder: &TempFolder, size: usize) -> SrtFile {
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join("video.mp4");
    fs::write(video.with_extension("srt"), vec![b' '; size]).expect(".srt de test");
    SrtFile::of_video(&video)
}

/// Le chemin d'une vidéo qui n'existe pas, à côté d'un `.srt` valide de `size` octets.
fn video_beside_srt_of_size(folder: &TempFolder, size: usize) -> PathBuf {
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join("video.mp4");
    let mut bytes = CUE.as_bytes().to_vec();
    bytes.resize(size, b' ');
    fs::write(video.with_extension("srt"), bytes).expect(".srt de test");
    video
}

// Un `.srt` de plus de 2 Mo est illisible : refusé sans être chargé en entier
#[test]
fn an_srt_over_two_megabytes_is_unreadable() {
    let folder = TempFolder::new();
    let srt = srt_of_size(&folder, MAX_SRT_BYTES as usize + 1);

    assert_eq!(srt.read(), Err(SrtFileError::Unreadable));
}

// Un `.srt` de exactement 2 Mo reste lisible
#[test]
fn an_srt_of_exactly_two_megabytes_is_still_read() {
    let folder = TempFolder::new();
    let srt = srt_of_size(&folder, MAX_SRT_BYTES as usize);

    assert!(srt.read().is_ok());
}

// Un `.srt` valide de plus de 2 Mo : la version sous-titrée le refuse avant toute lecture de la vidéo
// (`NoCaptions`, pas `CannotRead` qui viendrait de la vidéo absente ici)
#[test]
fn a_subtitled_version_is_refused_for_an_srt_over_two_megabytes() {
    let folder = TempFolder::new();
    let video = video_beside_srt_of_size(&folder, MAX_SRT_BYTES as usize + 1);

    assert_eq!(
        create_subtitled_video(&video),
        Err(SubtitledError::NoCaptions)
    );
}

// Un `.srt` valide de exactement 2 Mo passe la limite : l'échec vient alors de la vidéo absente
#[test]
fn a_subtitled_version_reads_an_srt_of_exactly_two_megabytes() {
    let folder = TempFolder::new();
    let video = video_beside_srt_of_size(&folder, MAX_SRT_BYTES as usize);

    assert_eq!(
        create_subtitled_video(&video),
        Err(SubtitledError::CannotRead)
    );
}

// « Chercher » de 85 caractères, ou « Remplacer par » de 85 : refusé ; 84 caractères passent (on compte
// les caractères, pas les octets)
#[test]
fn a_search_or_replacement_over_84_characters_is_refused() {
    let texts = vec!["un texte".to_string()];
    let too_long = "é".repeat(85);

    assert_eq!(
        replace_everywhere(&texts, &too_long, "b").err(),
        Some(ReplaceError::TooLong)
    );
    assert_eq!(
        replace_everywhere(&texts, "é", &too_long).err(),
        Some(ReplaceError::TooLong)
    );
    assert!(replace_everywhere(&texts, &"é".repeat(84), "b").is_ok());
}
