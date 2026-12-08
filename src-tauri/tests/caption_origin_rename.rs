// US-033 : le renommage d'une vidéo fait suivre sa transcription de départ (`follow_video_rename`). Le vrai
// disque (dossier temporaire, jamais le vrai `%LOCALAPPDATA%`), aucune fenêtre. Ces tests vivent ici pour
// garder `caption_origin.rs` sous 300 lignes ; leur contenu n'a pas changé.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::editing_session::{
    Begun, CaptionsEditing, PhraseView, RevertResult,
};
use wouzz_lib::features::captions::infrastructure::caption_origin_store::{
    FileCaptionOriginStore, follow_video_rename,
};

const SRT: &str = "1\n00:01:24,300 --> 00:01:27,900\ntableau croisé dinamique\n\n\
2\n00:02:10,000 --> 00:02:11,500\neuh voilà\n\n\
3\n00:02:12,000 --> 00:02:14,000\nà demain\n\n";

/// Une autre vidéo, aux heures qui ne sont pas celles de `SRT`.
const FOREIGN_SRT: &str = "1\n00:09:00,000 --> 00:09:02,000\nune autre vidéo\n\n";

const ORIGINAL_TEXTS: [&str; 3] = ["tableau croisé dinamique", "euh voilà", "à demain"];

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

// Vidéo sans origine renommée vers un nom où traîne une origine orpheline : l'orpheline est supprimée,
// et le retour à l'origine rend la transcription de la vidéo renommée
#[test]
fn a_video_without_origin_removes_the_orphan_origin_under_its_new_name() {
    let folder = TempFolder::new();
    let video = video_with_srt(&folder);
    let store = origin_store(&folder);
    let renamed = folder.0.join("Mon tutoriel.mp4");
    fs::write(&renamed, b"video").expect("ancienne vidéo");
    fs::write(
        renamed.with_extension("srt"),
        SRT.replace("dinamique", "autre"),
    )
    .expect("srt de l'ancienne vidéo");
    opened(&folder, &renamed).save(&texts(&ORIGINAL_TEXTS), None);
    fs::remove_file(&renamed).expect("suppression de l'ancienne vidéo");
    fs::remove_file(renamed.with_extension("srt")).expect("suppression du srt");
    assert_eq!(
        fs::read_dir(folder.0.join("origine"))
            .expect("dossier des origines")
            .count(),
        1,
        "l'orpheline est là avant le renommage"
    );
    fs::rename(&video, &renamed).expect("renommage de la vidéo");
    fs::rename(video.with_extension("srt"), renamed.with_extension("srt"))
        .expect("renommage du .srt");

    follow_video_rename(store.as_ref(), &video, &renamed);

    assert_eq!(
        fs::read_dir(folder.0.join("origine"))
            .expect("dossier des origines")
            .count(),
        0,
        "l'orpheline est supprimée"
    );
    let phrases = reverted(opened(&folder, &renamed).revert_to_origin(None));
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
