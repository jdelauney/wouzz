// US-040 (@integration) : les profils d'export du créateur, enregistrés dans `export-profiles.json`
// d'un dossier temporaire, et le dernier profil utilisé dans `settings.json`. Un « relancement » est un nouveau lecteur du même dossier.

mod common;

use std::fs;

use common::TempFolder;
use wouzz_lib::features::export::domain::export_profile::ExportProfile;
use wouzz_lib::features::export::domain::export_profile_book::{PersonalProfile, ProfileError};
use wouzz_lib::features::export::domain::profile_settings::{Definition, ProfileSettings};
use wouzz_lib::features::export::infrastructure::export_profile_commands::{
    delete_profile, rename_profile,
};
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

// US-040-1 – « Mettre à jour » : le profil garde les nouveaux réglages
#[test]
fn us_040_1_mettre_a_jour_le_profil_garde_les_nouveaux_reglages() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    let (_, id) = store
        .add(profile("Formation interne", Definition::Hd))
        .expect("enregistré");

    store
        .update(&id, settings(Definition::FullHd))
        .expect("mis à jour");

    let book = ExportProfilesStore::new(folder.0.clone())
        .load()
        .expect("relu");
    let found = book.find(&id).expect("même profil");
    assert_eq!(found.settings, settings(Definition::FullHd));
    assert_eq!(names(&store), ["Formation interne"]);
}

#[test]
fn a_file_saved_without_limit_is_still_read_and_a_limit_is_kept() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    let old = r#"{"version":1,"profiles":[{"name":"Intranet","base":"youtube","definition":"720p","quality":3,"sound":"normal"}]}"#;
    fs::write(folder.0.join(FILE), old).expect("ancien fichier");
    let store = ExportProfilesStore::new(folder.0.clone());
    let read = store.load().expect("lecture");
    assert_eq!(read.personals()[0].settings.max_megabytes, None);

    let limited = |max_megabytes| PersonalProfile {
        name: "Messagerie".to_string(),
        base: "max-size".to_string(),
        settings: ProfileSettings {
            max_megabytes,
            ..ExportProfile::MAX_SIZE.default_settings()
        },
    };
    for refused in [None, Some(0)] {
        assert!(matches!(
            store.add(limited(refused)),
            Err(ProfileSaveError::Refused(ProfileError::InvalidSettings))
        ));
    }
    store.add(limited(Some(25))).expect("enregistré");

    let book = store.load().expect("relu");
    let found = book.find("personal:Messagerie").expect("profil");
    let limit = found.recipe(None).limit.expect("limite");
    assert_eq!(limit.max_bytes(), 25_000_000);
    assert_eq!(names(&store), ["Intranet", "Messagerie"]);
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

// US-040-3 – « YouTube » : ni suppression ni modification
#[test]
fn us_040_3_youtube_ni_suppression_ni_modification() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    store
        .add(profile("Intranet", Definition::Hd))
        .expect("enregistré");
    let saved = fs::read(folder.0.join(FILE)).expect("fichier");

    // Fournis, déguisés en profils personnels, ou inconnus.
    for id in [
        "youtube",
        "archive",
        "personal:YouTube",
        "personal:intranet",
    ] {
        let refusals = [
            store.update(id, settings(Definition::FullHd)).map(drop),
            store.rename(id, "Autre").map(drop),
            store.delete(id).map(drop),
        ];
        for refusal in refusals {
            assert!(
                matches!(
                    refusal,
                    Err(ProfileSaveError::Refused(ProfileError::NotEditable))
                ),
                "{id}: {refusal:?}"
            );
        }
    }

    assert_eq!(fs::read(folder.0.join(FILE)).expect("fichier"), saved);
    let youtube = store.load().expect("lecture").find("youtube");
    assert_eq!(youtube.expect("fourni").label, "YouTube");
}

// US-040-3 – Dernier profil utilisé supprimé : « YouTube » est présélectionné
#[test]
fn us_040_3_dernier_profil_utilise_supprime_youtube_est_preselectionne() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    let settings = folder.service();
    let (_, id) = store
        .add(profile("Intranet", Definition::Hd))
        .expect("enregistré");
    settings.save_last_export_profile(&id).expect("gardé");

    delete_profile(&store, &settings, &id).expect("supprimé");

    // Un profil recréé sous le même nom ne reprend pas la présélection.
    store
        .add(profile("Intranet", Definition::Hd))
        .expect("recréé");
    let book = store.load().expect("lecture");
    let last = folder.service().last_export_profile();
    assert_eq!(book.preselected(last.as_deref()).id, "youtube");
}

#[test]
fn renaming_the_last_used_profile_keeps_it_preselected() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    let settings = folder.service();
    store
        .add(profile("Formation interne", Definition::Hd))
        .expect("enregistré");
    store
        .add(profile("Autre", Definition::Original))
        .expect("enregistré");
    let id = "personal:Formation interne";
    settings.save_last_export_profile(id).expect("gardé");

    let (_, renamed) = rename_profile(&store, &settings, id, " Intranet ").expect("renommé");
    // Seules les majuscules changent : le nom n'est pas « déjà pris » par lui-même.
    let (book, renamed) =
        rename_profile(&store, &settings, &renamed, "INTRANET").expect("majuscules");

    assert_eq!(names(&store), ["INTRANET", "Autre"]);
    let last = folder.service().last_export_profile();
    assert_eq!(last.as_deref(), Some(renamed.as_str()));
    let found = book.preselected(last.as_deref());
    assert_eq!(found.settings, self::settings(Definition::Hd));
}

#[test]
fn a_taken_or_invalid_new_name_changes_nothing() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    store
        .add(profile("Intranet", Definition::Hd))
        .expect("enregistré");
    store
        .add(profile("Autre", Definition::Original))
        .expect("enregistré");
    let saved = fs::read(folder.0.join(FILE)).expect("fichier");

    for (name, reason) in [
        ("autre", ProfileError::NameTaken),
        ("YouTube", ProfileError::NameTaken),
        ("", ProfileError::EmptyName),
        ("a/b", ProfileError::ForbiddenCharacter),
    ] {
        let refusal = store.rename("personal:Intranet", name);
        assert!(
            matches!(refusal, Err(ProfileSaveError::Refused(found)) if found == reason),
            "{name:?}: {refusal:?}"
        );
    }

    assert_eq!(fs::read(folder.0.join(FILE)).expect("fichier"), saved);
}

#[test]
fn unwritable_settings_lose_no_profile_on_rename() {
    let folder = TempFolder::new();
    let store = ExportProfilesStore::new(folder.0.clone());
    let settings = folder.service();
    let (_, id) = store
        .add(profile("Intranet", Definition::Hd))
        .expect("enregistré");
    settings.save_last_export_profile(&id).expect("gardé");
    // Un dossier à la place du fichier : les réglages ne peuvent plus être écrits.
    let file = folder.0.join("settings.json");
    fs::remove_file(&file).expect("retiré");
    fs::create_dir_all(file.join("occupé")).expect("dossier");

    rename_profile(&store, &settings, &id, "Formation").expect("renommé");

    assert_eq!(names(&store), ["Formation"]);
}
