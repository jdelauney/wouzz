// US-006 (@integration) : la fin d'un enregistrement. Le dossier des vidéos est un dossier
// temporaire unique, supprimé à la fin de chaque test ; « ouvrir » est une doublure qui note ce
// qu'on lui demande, au lieu de lancer le lecteur de Windows.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use common::TempFolder;
use wouzz_lib::features::recording::domain::video_rename::NameRefusal;
use wouzz_lib::features::recording::finish::{
    FinishDesk, MoveRefused, OpenRefused, RenameError, VideoAccessError, VideoFolder,
};
use wouzz_lib::features::recording::infrastructure::video_move::move_without_replacing;
use wouzz_lib::features::recording::{FinishedVideo, VideoState};

const VIDEO_NAME: &str = "2026-12-06 14-32.mp4";
const FOUR_MINUTES_TWELVE: Duration = Duration::from_secs(252);

/// Le vrai dossier d'essai pour `exists` ; ce qu'on « ouvre » ou « affiche » est seulement noté.
#[derive(Default)]
struct RecordingFolder {
    opened: Mutex<Vec<PathBuf>>,
    revealed: Mutex<Vec<PathBuf>>,
}

impl VideoFolder for RecordingFolder {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn open(&self, path: &Path) -> Result<(), OpenRefused> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }

    fn reveal(&self, path: &Path) -> Result<(), OpenRefused> {
        self.revealed.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }

    // Le vrai renommage de Windows, dans le dossier d'essai : c'est lui qu'on éprouve.
    fn move_without_replacing(&self, from: &Path, to: &Path) -> Result<(), MoveRefused> {
        move_without_replacing(from, to)
    }
}

/// Une vidéo « enregistrée » dans `<dossier temporaire>\Wouzz`, son fichier bien présent.
fn recorded_video(folder: &TempFolder) -> FinishedVideo {
    let wouzz = folder.0.join("Wouzz");
    fs::create_dir_all(&wouzz).expect("dossier de test");
    let path = wouzz.join(VIDEO_NAME);
    fs::write(&path, b"mp4").expect("fichier de test");
    FinishedVideo::finalizing(path, FOUR_MINUTES_TWELVE)
}

fn ready_desk(folder: &TempFolder) -> (FinishDesk, u32) {
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(folder));
    desk.mark_ready(id);
    (desk, id)
}

// US-006-1 – Arrêt d'un enregistrement : la fenêtre affiche le nom et la durée, « Ouvrir » et « Afficher dans le dossier »
#[test]
fn ready_video_shows_its_name_and_duration_and_can_be_opened_and_revealed() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();

    let view = desk.view(id, &system).expect("vidéo connue");
    assert_eq!(view.name, "2026-12-06 14-32");
    assert_eq!(view.file_name, VIDEO_NAME);
    assert_eq!(view.duration, "4 min 12 s");
    assert_eq!(view.state, VideoState::Ready);

    let expected = folder.0.join("Wouzz").join(VIDEO_NAME);
    desk.open(id, &system).expect("ouverture");
    desk.reveal(id, &system).expect("affichage dans le dossier");
    assert_eq!(
        *system.opened.lock().unwrap(),
        std::slice::from_ref(&expected)
    );
    assert_eq!(
        *system.revealed.lock().unwrap(),
        std::slice::from_ref(&expected)
    );
}

// Vidéo encore en finalisation : le nom et la durée sont connus, mais rien ne s'ouvre encore
#[test]
fn video_still_finalizing_cannot_be_opened() {
    let folder = TempFolder::new();
    let desk = FinishDesk::default();
    let id = desk.register(recorded_video(&folder));
    let system = RecordingFolder::default();

    let view = desk.view(id, &system).expect("vidéo connue");
    assert_eq!(view.state, VideoState::Finalizing);
    assert_eq!(view.duration, "4 min 12 s");
    assert_eq!(desk.open(id, &system), Err(VideoAccessError::NotReady));
    assert!(system.opened.lock().unwrap().is_empty());
}

// US-006 – Vidéo supprimée entre-temps : « Ouvrir » le dit clairement
#[test]
fn deleted_video_is_reported_as_missing_when_opening() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();
    fs::remove_file(folder.0.join("Wouzz").join(VIDEO_NAME)).expect("suppression");

    let error = desk.open(id, &system).expect_err("vidéo supprimée");

    assert_eq!(error, VideoAccessError::Missing(VIDEO_NAME.to_string()));
    let message = error.message();
    assert!(message.contains("introuvable"), "{message}");
    assert!(message.contains(VIDEO_NAME), "{message}");
    assert!(message.contains(r"Vidéos\Wouzz"), "{message}");
    // Ni le chemin du système, ni une erreur brute.
    assert!(
        !message.contains(folder.0.to_string_lossy().as_ref()),
        "{message}"
    );
    assert!(system.opened.lock().unwrap().is_empty());
    assert_eq!(
        desk.view(id, &system).expect("vidéo connue").state,
        VideoState::Missing
    );
    assert!(matches!(
        desk.reveal(id, &system),
        Err(VideoAccessError::Missing(_))
    ));
}

// Vidéo disparue : le dossier, lui, reste ouvrable
#[test]
fn folder_stays_openable_when_the_video_is_missing() {
    let folder = TempFolder::new();
    let (desk, id) = ready_desk(&folder);
    let system = RecordingFolder::default();
    fs::remove_file(folder.0.join("Wouzz").join(VIDEO_NAME)).expect("suppression");

    desk.open_folder(id, &system).expect("dossier");

    assert_eq!(*system.opened.lock().unwrap(), [folder.0.join("Wouzz")]);
}

// Deux arrêts de suite : une fenêtre de fin par vidéo, chacune garde la sienne
#[test]
fn two_videos_in_a_row_keep_their_own_window_state() {
    let folder = TempFolder::new();
    let desk = FinishDesk::default();
    let first = desk.register(recorded_video(&folder));
    let second = desk.register(FinishedVideo::finalizing(
        folder.0.join("Wouzz").join("autre.mp4"),
        Duration::from_secs(45),
    ));
    desk.mark_ready(first);
    let system = RecordingFolder::default();

    assert_ne!(first, second);
    assert_eq!(desk.view(first, &system).unwrap().state, VideoState::Ready);
    let other = desk.view(second, &system).unwrap();
    assert_eq!(other.state, VideoState::Finalizing);
    assert_eq!(other.duration, "45 s");
    desk.forget(first);
    assert!(desk.view(first, &system).is_none());
    assert!(desk.view(second, &system).is_some());
}

fn wouzz_dir(folder: &TempFolder) -> PathBuf {
    folder.0.join("Wouzz")
}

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

    for typed in ["CON", "nul", "COM1", "aux.txt", "..", "."] {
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
