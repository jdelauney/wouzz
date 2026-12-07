// US-006 (@integration) : renommer la vidéo à la fin d'un enregistrement. Le vrai renommage de Windows
// (`MoveFileExW`) travaille dans un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use std::fs;
use std::path::PathBuf;

use common::TempFolder;
use common::finish_support::{RecordingFolder, VIDEO_NAME, ready_desk, recorded_video, wouzz_dir};
use wouzz_lib::features::recording::VideoState;
use wouzz_lib::features::recording::domain::video_rename::NameRefusal;
use wouzz_lib::features::recording::finish::{FinishDesk, RenameError, VideoAccessError};

/// Une autre vidéo, déjà dans le dossier, au contenu reconnaissable.
fn other_video(folder: &TempFolder, name: &str) -> PathBuf {
    let path = wouzz_dir(folder).join(name);
    fs::write(&path, b"autre video").expect("autre vidéo");
    path
}

fn assert_kept(folder: &TempFolder, desk: &FinishDesk, id: u32) {
    assert!(
        wouzz_dir(folder).join(VIDEO_NAME).exists(),
        "ancien nom perdu"
    );
    let view = desk.view(id, &RecordingFolder::default()).expect("vidéo");
    assert_eq!(view.file_name, VIDEO_NAME);
    assert_eq!(
        fs::read(wouzz_dir(folder).join(VIDEO_NAME)).unwrap(),
        b"mp4"
    );
}

// US-006-2 – Renommer en « TCD – épisode 1 » : le fichier porte le nouveau nom
#[test]
fn renaming_gives_the_file_its_new_name() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();

    let view = desk
        .rename(id, "  TCD – épisode 1 ", &system)
        .expect("renommage");

    assert_eq!(view.file_name, "TCD – épisode 1.mp4");
    assert_eq!(view.name, "TCD – épisode 1");
    assert_eq!(view.state, VideoState::Ready);
    let renamed = wouzz_dir(&folder).join("TCD – épisode 1.mp4");
    assert_eq!(fs::read(&renamed).unwrap(), b"mp4");
    assert!(!wouzz_dir(&folder).join(VIDEO_NAME).exists());
    // « Ouvrir » et « Afficher dans le dossier » suivent le nouveau nom.
    desk.open(id, &system).expect("ouverture");
    desk.reveal(id, &system).expect("affichage");
    assert_eq!(
        *system.opened.lock().unwrap(),
        std::slice::from_ref(&renamed)
    );
    assert_eq!(
        *system.revealed.lock().unwrap(),
        std::slice::from_ref(&renamed)
    );
}

// Renommer sans rien changer : rien ne bouge
#[test]
fn renaming_to_the_same_name_changes_nothing() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);

    let view = desk
        .rename(id, "2026-12-06 14-32", &RecordingFolder::default())
        .expect("sans effet");

    assert_eq!(view.file_name, VIDEO_NAME);
    assert_kept(&folder, &desk, id);
}

// Renommer seulement la casse de la même vidéo reste possible
#[test]
fn renaming_only_the_case_of_the_same_video_is_allowed() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();
    desk.rename(id, "TCD", &system).expect("premier nom");

    let view = desk.rename(id, "tcd", &system).expect("casse seule");

    assert_eq!(view.file_name, "tcd.mp4");
    let names: Vec<String> = fs::read_dir(wouzz_dir(&folder))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["tcd.mp4"]);
}

// US-006-3 – Nom déjà pris : refusé, la vidéo garde son ancien nom
#[test]
fn taken_name_is_refused_and_the_other_video_is_not_overwritten() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let other = other_video(&folder, "TCD – épisode 1.mp4");

    for typed in ["TCD – épisode 1", "tcd – ÉPISODE 1", "TCD – épisode 1.mp4"] {
        let error = desk
            .rename(id, typed, &RecordingFolder::default())
            .expect_err("nom déjà pris");
        assert!(
            matches!(error, RenameError::Taken(_)),
            "{typed} : {error:?}"
        );
        let message = error.message();
        assert!(message.contains("existe déjà"), "{message}");
        // Un nom libre, proche de celui tapé, est proposé pour ne pas avoir à le chercher.
        assert!(message.contains("Essayez par exemple « "), "{message}");
        assert!(message.to_lowercase().contains("épisode 2 »"), "{message}");
        assert!(
            !message.contains(folder.0.to_string_lossy().as_ref()),
            "{message}"
        );
    }

    assert_eq!(
        fs::read(&other).unwrap(),
        b"autre video",
        "l'autre vidéo est intacte"
    );
    assert_kept(&folder, &desk, id);
}

// Nom avec un caractère interdit : refusé, ancien nom gardé
#[test]
fn name_with_a_forbidden_character_is_refused() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);

    for typed in ["TCD : épisode 1", "Ventes/2026", "a*b", "..\\evil", "x?"] {
        let error = desk
            .rename(id, typed, &RecordingFolder::default())
            .expect_err("caractère interdit");
        assert!(
            matches!(error, RenameError::Name(NameRefusal::ForbiddenChar(_))),
            "{typed}"
        );
    }

    assert_kept(&folder, &desk, id);
    assert_eq!(
        fs::read_dir(wouzz_dir(&folder)).unwrap().count(),
        1,
        "aucun fichier en plus"
    );
}

// Nom vide : refusé, ancien nom gardé
#[test]
fn empty_name_is_refused() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);

    for typed in ["", "   "] {
        let error = desk
            .rename(id, typed, &RecordingFolder::default())
            .expect_err("nom vide");
        assert_eq!(error, RenameError::Name(NameRefusal::Empty));
    }

    assert_kept(&folder, &desk, id);
}

// Nom réservé de Windows et « .. » : refusés, ancien nom gardé
#[test]
fn reserved_names_and_dots_are_refused() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);

    for typed in [
        "CON", "nul", "COM1", "aux.txt", "..", ".", "CONIN$", "conout$", "COM¹", "lpt³",
    ] {
        let result = desk.rename(id, typed, &RecordingFolder::default());
        assert!(matches!(result, Err(RenameError::Name(_))), "{typed}");
    }

    assert_kept(&folder, &desk, id);
}

// Vidéo encore en finalisation ou supprimée : pas de renommage
#[test]
fn a_video_that_is_finalizing_or_missing_cannot_be_renamed() {
    let folder = TempFolder::new();
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(&folder));
    let system = RecordingFolder::default();
    assert_eq!(
        desk.rename(id, "x", &system),
        Err(RenameError::Video(VideoAccessError::NotReady))
    );

    desk.mark_ready(id);
    fs::remove_file(wouzz_dir(&folder).join(VIDEO_NAME)).expect("suppression");
    let error = desk.rename(id, "x", &system).expect_err("introuvable");
    assert_eq!(
        error,
        RenameError::Video(VideoAccessError::Missing(VIDEO_NAME.to_string()))
    );
    assert!(!wouzz_dir(&folder).join("x.mp4").exists());
    assert_eq!(
        desk.rename(99, "x", &system),
        Err(RenameError::Video(VideoAccessError::Unknown))
    );
}

// Vidéo ouverte dans un autre programme : refus clair, ancien nom gardé
#[test]
fn a_video_locked_by_another_program_keeps_its_name() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    // Un lecteur qui ouvre le fichier sans autoriser le renommage (partage refusé).
    let _player = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(wouzz_dir(&folder).join(VIDEO_NAME))
            .expect("ouverture par le lecteur")
    };

    let error = desk
        .rename(id, "Nouveau", &RecordingFolder::default())
        .expect_err("fichier verrouillé");

    assert_eq!(error, RenameError::InUse);
    assert!(error.message().contains("ouverte dans un autre programme"));
    assert_kept(&folder, &desk, id);
}
