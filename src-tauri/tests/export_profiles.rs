// US-040 (@integration) : les profils d'export du créateur, enregistrés dans `export-profiles.json`
// d'un dossier temporaire. Un « relancement » est un nouveau lecteur du même dossier.

mod common;

use std::fs;

use common::TempFolder;
use wouzz_lib::features::export::domain::export_profile::ExportProfile;
use wouzz_lib::features::export::domain::export_profile_book::{PersonalProfile, ProfileError};
use wouzz_lib::features::export::domain::profile_settings::{Definition, ProfileSettings};
use wouzz_lib::features::export::infrastructure::export_profiles_store::{
    ExportProfilesStore, ProfileSaveError,
};

const FILE: &str = "export-profiles.json";

fn settings(definition: Definition) -> ProfileSettings {
    ProfileSettings {
        definition,
        ..ExportProfile::YOUTUBE.default_settings()
    }
}

fn profile(name: &str, definition: Definition) -> PersonalProfile {
    PersonalProfile {
        name: name.to_string(),
        base: "youtube".to_string(),
        settings: settings(definition),
    }
}

fn refusal(store: &ExportProfilesStore, name: &str) -> ProfileError {
    match store.add(profile(name, Definition::Original)) {
        Err(ProfileSaveError::Refused(reason)) => reason,
        other => panic!("{name:?} aurait dû être refusé : {other:?}"),
    }
}

fn names(store: &ExportProfilesStore) -> Vec<String> {
    let book = store.load().expect("lecture");
    book.personals()
        .iter()
        .map(|profile| profile.name.clone())
        .collect()
}

// US-040-2 – Nom refusé : un message, rien d'écrasé
#[test]
fn us_040_2_nom_refuse_un_message_rien_d_ecrase() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    store
        .add(profile("Formation interne", Definition::Hd))
        .expect("enregistré");
    let saved = fs::read(folder.0.join(FILE)).expect("fichier");
    let too_long = "a".repeat(41);
    let forbidden = [
        "Web/mobile",
        "a\\b",
        "a:b",
        "a*",
        "a?",
        "\"a\"",
        "<a>",
        "a|b",
        "a\nb",
    ];
    let cases = [
        ("", ProfileError::EmptyName, "un nom"),
        ("   ", ProfileError::EmptyName, "un nom"),
        ("Formation interne", ProfileError::NameTaken, "déjà pris"),
        (" formation INTERNE ", ProfileError::NameTaken, "déjà pris"),
        ("YouTube", ProfileError::NameTaken, "déjà pris"),
        ("léger", ProfileError::NameTaken, "déjà pris"),
        ("Taille maximale", ProfileError::NameTaken, "déjà pris"),
        (too_long.as_str(), ProfileError::NameTooLong, "trop long"),
    ];
    let forbidden_cases =
        forbidden.map(|name| (name, ProfileError::ForbiddenCharacter, "interdit"));

    for (name, reason, words) in cases.into_iter().chain(forbidden_cases) {
        assert_eq!(refusal(&store, name), reason, "{name:?}");
        assert!(reason.message().contains(words), "{}", reason.message());
    }

    assert_eq!(fs::read(folder.0.join(FILE)).expect("fichier"), saved);
    // La limite exacte, et un nom réservé de Windows : il n'est qu'une partie du nom de la vidéo.
    store
        .add(profile(&"é".repeat(40), Definition::Original))
        .expect("40 caractères");
    store
        .add(profile("CON", Definition::Original))
        .expect("accepté");
}

// US-040-2 – 20 profils personnels : le 21e est refusé
#[test]
fn us_040_2_20_profils_personnels_le_21e_est_refuse() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    for number in 1..=20 {
        store
            .add(profile(&format!("Profil {number}"), Definition::Original))
            .expect("enregistré");
    }

    let reason = refusal(&store, "Atelier");

    assert_eq!(reason, ProfileError::TooMany);
    assert!(reason.message().contains("20 profils personnels au plus"));
    assert_eq!(names(&store).len(), 20);
}

#[test]
fn a_saved_profile_is_read_again_after_a_relaunch() {
    let folder = TempFolder::new();
    let (_, id) = ExportProfilesStore::new(folder.0.clone())
        .add(profile("  Formation interne ", Definition::Hd))
        .expect("enregistré");

    let book = ExportProfilesStore::new(folder.0.clone())
        .load()
        .expect("relu");

    let found = book.preselected(Some(&id));
    assert_eq!(found.label, "Formation interne");
    assert_eq!(found.base, ExportProfile::YOUTUBE);
    assert_eq!(found.settings, settings(Definition::Hd));
}

#[test]
fn a_damaged_file_is_set_aside_and_the_provided_profiles_remain() {
    for damaged in [
        b"{pas du json".to_vec(),
        vec![0xFF, 0xFE, 0x00],
        br#"{"version":9,"profiles":[]}"#.to_vec(),
        vec![b' '; 70 * 1024],
    ] {
        let folder = TempFolder::new();
        fs::create_dir_all(&folder.0).expect("dossier");
        fs::write(folder.0.join(FILE), &damaged).expect("abîmé");
        let store = ExportProfilesStore::new(folder.0.clone());

        let book = store.load().expect("lecture");

        assert_eq!(book.all().len(), ExportProfile::ALL.len());
        let aside = folder.0.join(format!("{FILE}.abime"));
        assert_eq!(fs::read(aside).expect("mis de côté"), damaged);
        store
            .add(profile("Neuf", Definition::Original))
            .expect("enregistré");
    }
}

#[test]
fn an_invalid_entry_is_ignored_alone_and_the_file_is_kept_aside() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    let entry = |name: &str, base: &str, quality: u8| {
        format!(
            r#"{{"name":"{name}","base":"{base}","definition":"720p","quality":{quality},"sound":"normal"}}"#
        )
    };
    let text = format!(
        r#"{{"version":1,"profiles":[{},{},{},{},42,{}]}}"#,
        entry("Bon", "youtube", 3),
        entry("Hors bornes", "youtube", 9),
        entry("Base inconnue", "4k", 3),
        entry("a/b", "light", 3),
        entry("Aussi bon", "light", 0),
    );
    fs::write(folder.0.join(FILE), &text).expect("modifié à la main");
    let store = ExportProfilesStore::new(folder.0.clone());

    assert_eq!(names(&store), ["Bon", "Aussi bon"]);
    let aside = folder.0.join(format!("{FILE}.abime"));
    assert_eq!(fs::read_to_string(aside).expect("copie"), text);
}
