// US-033 : corriger le texte des sous-titres et l'enregistrer dans le `.srt`. Le vrai disque (dossier
// temporaire), aucune fenêtre : la correction (`CaptionsEditing`), les règles des textes et l'écriture.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_edit::TextProblem;
use wouzz_lib::features::captions::editing_session::{
    BeginError, Begun, CaptionsEditing, SaveResult,
};
use wouzz_lib::features::captions::infrastructure::caption_origin_store::FileCaptionOriginStore;

const SRT: &str = "1\n00:01:24,300 --> 00:01:27,900\ntableau croisé dinamique\n\n\
2\n00:02:10,000 --> 00:02:11,500\neuh voilà\n\n\
3\n00:02:12,000 --> 00:02:14,000\nà demain\n\n";

/// Une vidéo fictive et son `.srt` (au contenu donné) dans un dossier temporaire.
fn video_with_srt(folder: &TempFolder, srt: &str) -> PathBuf {
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join("2026-12-08 10-00.mp4");
    fs::write(&video, b"video").expect("vidéo de test");
    fs::write(video.with_extension("srt"), srt).expect("srt de test");
    video
}

fn srt_of(video: &Path) -> String {
    fs::read_to_string(video.with_extension("srt")).expect("lecture du .srt")
}

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

/// Le dossier des transcriptions de départ d'un test : à côté de la vidéo, jamais le vrai `%LOCALAPPDATA%`.
fn origin_store_for(video: &Path) -> Arc<FileCaptionOriginStore> {
    let folder = video.parent().expect("dossier de la vidéo").join("origine");
    Arc::new(FileCaptionOriginStore::new(folder))
}

fn editing_for(video: &Path) -> CaptionsEditing {
    CaptionsEditing::new(origin_store_for(video))
}

fn opened(video: &Path) -> CaptionsEditing {
    let editing = editing_for(video);
    assert_eq!(editing.begin(1, video.to_path_buf()), Ok(Begun::Started));
    editing
}

fn timing_lines(srt: &str) -> Vec<&str> {
    srt.lines().filter(|line| line.contains("-->")).collect()
}

// « dinamique » corrigé en « dynamique » : le .srt le contient, les heures n'ont pas bougé
#[test]
fn a_corrected_text_is_written_in_the_srt_with_the_same_times() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);

    let result = editing.save(
        &texts(&["tableau croisé dynamique", "euh voilà", "à demain"]),
        None,
    );

    assert!(matches!(result, SaveResult::Saved(_)));
    let written = srt_of(&video);
    assert!(written.contains("tableau croisé dynamique"));
    assert!(!written.contains("dinamique"));
    assert_eq!(timing_lines(&written), timing_lines(SRT));
}

// Phrase « euh voilà » vidée : absente du .srt, les numéros sont refaits
#[test]
fn an_emptied_phrase_is_removed_and_the_numbers_are_redone() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);

    let result = editing.save(
        &texts(&["tableau croisé dinamique", "  ", "à demain"]),
        None,
    );

    let SaveResult::Saved(phrases) = result else {
        panic!("l'enregistrement devait réussir");
    };
    assert_eq!(phrases.len(), 2, "la page reçoit les phrases qui restent");
    let written = srt_of(&video);
    assert!(!written.contains("euh voilà"));
    assert_eq!(
        written,
        "1\n00:01:24,300 --> 00:01:27,900\ntableau croisé dinamique\n\n\
         2\n00:02:12,000 --> 00:02:14,000\nà demain\n\n"
    );
}

// Toutes les phrases vidées : le .srt est vide, il n'est pas supprimé
#[test]
fn all_phrases_emptied_leave_an_empty_srt() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);

    let result = editing.save(&texts(&["", "", ""]), None);

    assert_eq!(result, SaveResult::Saved(Vec::new()));
    assert_eq!(srt_of(&video), "");
}

// Texte de 3 lignes ou de 90 caractères : refusé, rien n'est écrit, le texte reste à raccourcir
#[test]
fn a_text_over_two_lines_or_42_characters_is_refused_and_nothing_is_written() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);
    let ninety = "a".repeat(90);

    let result = editing.save(&texts(&["un\ndeux\ntrois", &ninety, "à demain"]), None);

    let SaveResult::Invalid(problems) = result else {
        panic!("les textes devaient être refusés");
    };
    let found: Vec<(usize, TextProblem)> = problems
        .iter()
        .map(|found| (found.index, found.problem))
        .collect();
    assert_eq!(
        found,
        vec![
            (0, TextProblem::TooManyLines),
            (1, TextProblem::LineTooLong)
        ]
    );
    assert_eq!(srt_of(&video), SRT, "le .srt n'a pas bougé");
}

// Deux lignes de 42 caractères : la limite exacte est acceptée
#[test]
fn two_lines_of_exactly_42_characters_are_accepted() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);
    let line = "b".repeat(42);
    let two_lines = format!("{line}\n{line}");

    let result = editing.save(&texts(&[&two_lines, "euh voilà", "à demain"]), None);

    assert!(matches!(result, SaveResult::Saved(_)));
    assert!(srt_of(&video).contains(&two_lines));
}

// Caractère de contrôle : refusé (le .srt ne les porte pas)
#[test]
fn a_control_character_is_refused() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);

    let result = editing.save(&texts(&["tab\tulation", "euh voilà", "à demain"]), None);

    let SaveResult::Invalid(problems) = result else {
        panic!("le texte devait être refusé");
    };
    assert_eq!(problems[0].problem, TextProblem::ControlCharacter);
}

// .srt ouvert dans un autre logiciel : message, .srt intact, corrections rejouables
#[cfg(windows)]
#[test]
fn a_locked_srt_stays_intact_and_the_save_can_be_retried() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);
    let corrected = texts(&["tableau croisé dynamique", "euh voilà", "à demain"]);

    let lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(video.with_extension("srt"))
        .expect("verrou");
    let blocked = editing.save(&corrected, None);
    drop(lock);

    assert_eq!(blocked, SaveResult::WriteFailed);
    assert_eq!(srt_of(&video), SRT, "le .srt n'a pas bougé");
    assert!(
        !video.with_extension("srt.tmp").exists(),
        "aucun fichier de travail ne reste"
    );
    assert!(matches!(
        editing.save(&corrected, None),
        SaveResult::Saved(_)
    ));
    assert!(srt_of(&video).contains("dynamique"));
}

// Une vidéo renommée entre-temps : le .srt suivi par le renommage est celui qui est écrit
#[test]
fn the_srt_of_the_renamed_video_is_the_one_written() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);
    let renamed = folder.0.join("Mon tutoriel.mp4");
    fs::rename(&video, &renamed).expect("renommage de la vidéo");
    fs::rename(video.with_extension("srt"), renamed.with_extension("srt"))
        .expect("renommage du .srt");

    let result = editing.save(
        &texts(&["tableau croisé dynamique", "euh voilà", "à demain"]),
        Some(renamed.clone()),
    );

    assert!(matches!(result, SaveResult::Saved(_)));
    assert!(srt_of(&renamed).contains("dynamique"));
}

// .srt illisible ou vide : l'éditeur ne s'ouvre pas ; une autre vidéo ouverte : refus
#[test]
fn the_editor_does_not_open_on_an_unreadable_srt_nor_on_two_videos() {
    let folder = TempFolder::new();
    let broken = video_with_srt(&folder, "rien de lisible ici");
    let editing = editing_for(&broken);

    assert_eq!(
        editing.begin(1, broken),
        Err(BeginError::Unreadable),
        "un .srt sans phrase lisible"
    );

    let good = TempFolder::new();
    let video = video_with_srt(&good, SRT);
    assert_eq!(editing.begin(2, video.clone()), Ok(Begun::Started));
    assert_eq!(editing.begin(2, video.clone()), Ok(Begun::AlreadyOpen));
    assert_eq!(editing.begin(3, video), Err(BeginError::OtherVideoOpen));
}

// Un nombre de textes qui ne correspond pas aux phrases : refusé, rien n'est écrit
#[test]
fn texts_that_do_not_match_the_phrases_are_refused() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder, SRT);
    let editing = opened(&video);

    assert_eq!(
        editing.save(&texts(&["un seul"]), None),
        SaveResult::Refused
    );
    assert_eq!(srt_of(&video), SRT);
}
