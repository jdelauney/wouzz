// US-033 : « Remplacer » partout et « Revenir au texte d'origine ». Le vrai disque (dossier temporaire,
// jamais le vrai `%LOCALAPPDATA%`), aucune fenêtre : la correction (`CaptionsEditing`), la
// transcription de départ gardée une fois, et son renommage avec la vidéo.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::domain::caption_edit::ReplaceError;
use wouzz_lib::features::captions::editing_session::{
    BeginError, Begun, CaptionsEditing, PhraseView, ReplaceResult, RevertResult, SaveResult,
};
use wouzz_lib::features::captions::infrastructure::caption_origin_store::{
    FileCaptionOriginStore, follow_video_rename,
};

const SRT: &str = "1\n00:01:24,300 --> 00:01:27,900\ntableau croisé dinamique\n\n\
2\n00:02:10,000 --> 00:02:11,500\neuh voilà\n\n\
3\n00:02:12,000 --> 00:02:14,000\nà demain\n\n";

/// Une autre vidéo, aux heures qui ne sont pas celles de `SRT`.
const FOREIGN_SRT: &str = "1\n00:09:00,000 --> 00:09:02,000\nune autre vidéo\n\n";

fn video_with_srt(folder: &TempFolder) -> PathBuf {
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join("2026-12-08 10-00.mp4");
    fs::write(&video, b"video").expect("vidéo de test");
    fs::write(video.with_extension("srt"), SRT).expect("srt de test");
    video
}

fn origin_store(folder: &TempFolder) -> Arc<FileCaptionOriginStore> {
    Arc::new(FileCaptionOriginStore::new(folder.0.join("origine")))
}

fn opened(folder: &TempFolder, video: &Path) -> CaptionsEditing {
    let editing = CaptionsEditing::new(origin_store(folder));
    assert_eq!(editing.begin(1, video.to_path_buf()), Ok(Begun::Started));
    editing
}

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

fn texts_of(phrases: &[PhraseView]) -> Vec<&str> {
    phrases.iter().map(|phrase| phrase.text.as_str()).collect()
}

fn reverted(result: RevertResult) -> Vec<PhraseView> {
    match result {
        RevertResult::Reverted(phrases) => phrases,
        other => panic!("le retour à l'origine devait réussir : {other:?}"),
    }
}

const ORIGINAL_TEXTS: [&str; 3] = ["tableau croisé dinamique", "euh voilà", "à demain"];

// « dinamique » dans trois phrases, remplacé : trois phrases corrigées, rien d'écrit
#[test]
fn a_word_is_replaced_in_every_phrase_and_nothing_is_written() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);
    let current = texts(&["un dinamique", "deux dinamique", "dinamique trois"]);

    let result = editing.replace(&current, "dinamique", "dynamique");

    let ReplaceResult::Done(done) = result else {
        panic!("le remplacement devait aboutir");
    };
    assert_eq!(done.replaced, 3);
    assert!(done.skipped.is_empty());
    assert_eq!(
        done.texts,
        texts(&["un dynamique", "deux dynamique", "dynamique trois"])
    );
    assert_eq!(
        fs::read_to_string(video.with_extension("srt")).expect("srt"),
        SRT,
        "le .srt n'est écrit qu'à « Enregistrer »"
    );
}

// Remplacer un mot absent : « Aucune phrase ne contient … »
#[test]
fn replacing_a_word_nobody_contains_finds_nothing() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);

    let result = editing.replace(&texts(&ORIGINAL_TEXTS), "absent", "présent");

    assert_eq!(result, ReplaceResult::NothingFound);
}

// Remplacer qui dépasse deux lignes : la phrase est signalée et laissée telle quelle
#[test]
fn a_replacement_over_two_lines_is_reported_and_left_as_it_was() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);
    let forty = "a".repeat(40);
    let current = texts(&[&forty, "bonjour", "à demain"]);

    let result = editing.replace(&current, "a", "aaa");

    let ReplaceResult::Done(done) = result else {
        panic!("le remplacement devait aboutir");
    };
    assert_eq!(done.skipped, vec![0], "la phrase trop longue est signalée");
    assert_eq!(done.texts[0], forty, "et laissée telle quelle");
    assert_eq!(done.texts[2], "à demaaain", "les autres sont corrigées");
    assert_eq!(done.replaced, 1);
}

// Texte cherché vide, identique au remplacement, ou avec un caractère de contrôle : refusé
#[test]
fn a_search_or_replacement_that_does_not_fit_is_rejected() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);
    let current = texts(&ORIGINAL_TEXTS);

    assert_eq!(
        editing.replace(&current, "", "x"),
        ReplaceResult::Rejected(ReplaceError::EmptySearch)
    );
    assert_eq!(
        editing.replace(&current, "voilà", "voilà"),
        ReplaceResult::Rejected(ReplaceError::SameText)
    );
    assert_eq!(
        editing.replace(&current, "voilà", "tab\tulation"),
        ReplaceResult::Rejected(ReplaceError::ControlCharacter)
    );
    assert_eq!(
        editing.replace(&texts(&["un seul"]), "un", "deux"),
        ReplaceResult::Refused
    );
}

// Origine gardée une seule fois : deux enregistrements, l'origine reste la transcription de départ
#[test]
fn the_origin_is_kept_once_at_the_first_save() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);

    let first = editing.save(&texts(&["premier essai", "euh voilà", "à demain"]), None);
    let second = editing.save(&texts(&["second essai", "euh voilà", "à demain"]), None);

    assert!(matches!(first, SaveResult::Saved(_)));
    assert!(matches!(second, SaveResult::Saved(_)));
    let kept: Vec<_> = fs::read_dir(folder.0.join("origine"))
        .expect("dossier des origines")
        .collect();
    assert_eq!(kept.len(), 1, "un seul fichier d'origine, sans reste");
    let phrases = reverted(editing.revert_to_origin(None));
    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
    assert!(
        fs::read_to_string(video.with_extension("srt"))
            .expect("srt")
            .contains("second essai"),
        "le .srt garde les corrections, le retour à l'origine n'écrit rien"
    );
}

// Corrections enregistrées, éditeur rouvert : « Revenir au texte d'origine » rend la transcription de départ,
// y compris une phrase vidée entre-temps
#[test]
fn the_origin_comes_back_after_the_editor_is_reopened() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);
    editing.save(&texts(&["tableau croisé dynamique", "", "à demain"]), None);
    editing.end();

    let reopened = opened(&folder, &video);
    let phrases = reverted(reopened.revert_to_origin(None));

    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
    let saved = reopened.save(&texts(&ORIGINAL_TEXTS), None);
    assert!(
        matches!(saved, SaveResult::Saved(ref kept) if kept.len() == 3),
        "après le retour à l'origine, les trois phrases s'enregistrent"
    );
}

// Jamais enregistré : le .srt d'ouverture est l'origine
#[test]
fn without_a_kept_origin_the_opened_srt_is_the_origin() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);

    let phrases = reverted(editing.revert_to_origin(None));

    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
}

// Vidéo renommée : l'origine suit, le retour à l'origine reste possible
#[test]
fn the_origin_follows_the_renamed_video() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let store = origin_store(&folder);
    let editing = opened(&folder, &video);
    editing.save(&texts(&["corrigé", "euh voilà", "à demain"]), None);
    editing.end();
    let renamed = folder.0.join("Mon tutoriel.mp4");
    fs::rename(&video, &renamed).expect("renommage de la vidéo");
    fs::rename(video.with_extension("srt"), renamed.with_extension("srt"))
        .expect("renommage du .srt");

    follow_video_rename(store.as_ref(), &video, &renamed);

    let reopened = opened(&folder, &renamed);
    let phrases = reverted(reopened.revert_to_origin(None));
    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
}

// Le nouveau nom était libre : une origine orpheline restée sous ce nom est remplacée par celle de la vidéo
#[test]
fn an_orphan_origin_under_the_new_name_is_replaced_by_the_renamed_video_origin() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let store = origin_store(&folder);
    opened(&folder, &video).save(&texts(&["corrigé", "euh voilà", "à demain"]), None);
    let other = folder.0.join("Autre.mp4");
    fs::write(&other, b"video").expect("autre vidéo");
    fs::write(
        other.with_extension("srt"),
        SRT.replace("dinamique", "autre"),
    )
    .expect("srt");
    opened(&folder, &other).save(&texts(&["x", "euh voilà", "à demain"]), None);

    follow_video_rename(store.as_ref(), &video, &other);

    let phrases = reverted(opened(&folder, &other).revert_to_origin(None));
    assert_eq!(phrases[0].text, "tableau croisé dinamique");
}

// Une origine étrangère (autres heures, reste d'une vidéo supprimée sous ce nom) : le retour ignore
// cette origine, et le premier enregistrement la remplace par la transcription de la vidéo
#[test]
fn a_foreign_origin_is_ignored_then_replaced_at_the_first_save() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let store = origin_store(&folder);
    let old = folder.0.join("ancienne.mp4");
    fs::write(&old, b"video").expect("ancienne vidéo");
    fs::write(old.with_extension("srt"), FOREIGN_SRT).expect("srt de l'ancienne vidéo");
    opened(&folder, &old).save(&texts(&["une autre vidéo"]), None);
    let video = video_with_srt(&folder);
    follow_video_rename(store.as_ref(), &old, &video);

    let reopened = opened(&folder, &video);
    let phrases = reverted(reopened.revert_to_origin(None));
    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);

    reopened.save(&texts(&["corrigé", "euh voilà", "à demain"]), None);
    reopened.end();
    let phrases = reverted(opened(&folder, &video).revert_to_origin(None));
    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
}

// Toutes les phrases vidées et enregistrées : le `.srt` est vide, l'éditeur s'ouvre quand même grâce à
// l'origine, et « Revenir au texte d'origine » rend les trois phrases
#[test]
fn an_emptied_srt_reopens_when_an_origin_is_kept() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let editing = opened(&folder, &video);
    let saved = editing.save(&texts(&["", "", ""]), None);
    assert!(matches!(saved, SaveResult::Saved(ref kept) if kept.is_empty()));
    editing.end();

    let reopened = opened(&folder, &video);
    let phrases = reverted(reopened.revert_to_origin(None));
    assert_eq!(texts_of(&phrases), ORIGINAL_TEXTS);
}

// Un `.srt` vide sans origine gardée : l'éditeur ne s'ouvre pas, comme avant
#[test]
fn an_empty_srt_without_origin_does_not_open() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    fs::write(video.with_extension("srt"), "").expect("srt vide");
    let editing = CaptionsEditing::new(origin_store(&folder));

    assert_eq!(editing.begin(1, video), Err(BeginError::Unreadable));
}
