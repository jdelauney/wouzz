// US-017 (@integration) : les préréglages du créateur, gardés dans `presets.json` à part des réglages.
// Le dossier est un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use std::fs;
use std::io;
use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::settings::domain::appearance::{
    Appearance, PaletteColor, SpotlightAppearance,
};
use wouzz_lib::features::settings::domain::preset_book::{
    EffectSwitches, LoadedPresets, PresetBook, PresetContent, PresetError, PresetsStore,
};
use wouzz_lib::features::settings::infrastructure::presets_store::FilePresetsStore;
use wouzz_lib::features::settings::preset_service::{CreateError, PresetService};

fn content() -> PresetContent {
    let mut appearance = Appearance::tutorial();
    appearance.spotlight = SpotlightAppearance {
        radius: 220,
        ..appearance.spotlight
    };
    appearance.ring.color = PaletteColor::Violet;
    PresetContent {
        effects: EffectSwitches {
            ring: false,
            click_effects: true,
            key_display: false,
            spotlight: true,
            camera: false,
        },
        appearance,
        system_sound: true,
        captions: false,
    }
}

fn service_in(folder: &TempFolder) -> PresetService {
    PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())))
}

fn presets_file(folder: &TempFolder) -> std::path::PathBuf {
    folder.0.join("presets.json")
}

fn refused(error: PresetError) -> Result<(), CreateError> {
    Err(CreateError::Refused(error))
}

// US-017-3 – Un nom déjà pris est refusé sans tenir compte des majuscules ni des espaces autour
#[test]
fn name_must_be_unique_ignoring_case_and_surrounding_spaces() {
    let folder = TempFolder::new();
    let service = service_in(&folder);
    service
        .create("Formation en salle", content())
        .expect("création");

    assert_eq!(
        service.create("formation en salle", content()),
        refused(PresetError::NameTaken)
    );
    assert_eq!(
        service.create("  FORMATION EN SALLE  ", content()),
        refused(PresetError::NameTaken)
    );
    assert_eq!(
        service.create("tutoriel", content()),
        refused(PresetError::NameTaken)
    );
    assert_eq!(
        service.create(" Tutoriel ", content()),
        refused(PresetError::NameTaken)
    );
    assert_eq!(service.names(), vec!["Tutoriel", "Formation en salle"]);
}

// US-017-3 – Un nom vide, trop long ou avec un caractère de contrôle est refusé ; rien n'est écrit
#[test]
fn name_too_long_empty_or_with_control_character_is_refused() {
    let folder = TempFolder::new();
    let service = service_in(&folder);

    assert_eq!(
        service.create("", content()),
        refused(PresetError::EmptyName)
    );
    assert_eq!(
        service.create("   ", content()),
        refused(PresetError::EmptyName)
    );
    assert_eq!(
        service.create(&"a".repeat(41), content()),
        refused(PresetError::NameTooLong)
    );
    assert_eq!(
        service.create("Deux\nlignes", content()),
        refused(PresetError::ControlCharacter)
    );
    assert_eq!(
        service.create("Tab\tulation", content()),
        refused(PresetError::ControlCharacter)
    );
    assert_eq!(service.names(), vec!["Tutoriel"]);
    assert!(!presets_file(&folder).exists());

    // 40 caractères exactement : accepté, espaces du début et de la fin retirés.
    let limit = "b".repeat(40);
    service
        .create(&format!("  {limit} "), content())
        .expect("40 caractères");
    assert_eq!(service.names(), vec!["Tutoriel".to_string(), limit]);
}

// US-017-3 – 20 préréglages au plus, « Tutoriel » compris
#[test]
fn twenty_presets_at_most_tutorial_included() {
    let folder = TempFolder::new();
    let service = service_in(&folder);
    for number in 1..=19 {
        service
            .create(&format!("Préréglage {number}"), content())
            .expect("création");
    }
    assert_eq!(service.names().len(), 20);

    assert_eq!(
        service.create("Atelier", content()),
        refused(PresetError::TooMany)
    );
    assert_eq!(service.names().len(), 20);
    assert!(!service.names().contains(&"Atelier".to_string()));
}

// US-017-1 – Le préréglage créé est retrouvé à la relance, avec son contenu
#[test]
fn created_preset_is_kept_for_the_next_launch() {
    let folder = TempFolder::new();
    service_in(&folder)
        .create("Formation en salle", content())
        .expect("création");

    let loaded = FilePresetsStore::new(folder.0.clone()).load();

    assert!(!loaded.has_discarded);
    assert_eq!(loaded.book.names(), vec!["Tutoriel", "Formation en salle"]);
    assert_eq!(loaded.book.customs()[0].content, content());
}

// US-017 – Entrée abîmée écartée seule : les autres restent, et la relance le signale une seule fois
#[test]
fn damaged_entry_is_discarded_alone() {
    let folder = TempFolder::new();
    let good = serde_json::json!({ "name": "Formation en salle", "content": content() });
    let also_good = serde_json::json!({ "name": "Atelier", "content": content() });
    let no_name = serde_json::json!({ "name": "  ", "content": content() });
    let no_content = serde_json::json!({ "name": "Sans contenu" });
    let out_of_bounds = {
        let mut wild = serde_json::json!({ "name": "Hors bornes", "content": content() });
        wild["content"]["appearance"]["ring"]["size"] = serde_json::json!(999);
        wild
    };
    let file = serde_json::json!({
        "version": 1,
        "presets": [good, no_name, no_content, "du texte", out_of_bounds, also_good]
    });
    fs::create_dir_all(&folder.0).expect("dossier");
    fs::write(presets_file(&folder), file.to_string()).expect("fichier");

    let service = service_in(&folder);

    assert_eq!(
        service.names(),
        vec!["Tutoriel", "Formation en salle", "Atelier"]
    );
    assert!(service.take_discard_to_report());
    assert!(!service.take_discard_to_report());
}

// US-017 – Un fichier entièrement illisible : liste vide, fichier mis de côté, signalé
#[test]
fn unreadable_file_gives_an_empty_list_and_is_set_aside() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier");
    fs::write(presets_file(&folder), "{ pas du json").expect("fichier");

    let service = service_in(&folder);

    assert_eq!(service.names(), vec!["Tutoriel"]);
    assert!(service.take_discard_to_report());
    assert!(!presets_file(&folder).exists());
    assert!(folder.0.join("presets.json.abime").exists());
}

// US-017 – « Tutoriel » n'est jamais écrit dans presets.json, et une entrée de ce nom est écartée
#[test]
fn tutorial_is_never_written_to_the_presets_file() {
    let folder = TempFolder::new();
    let service = service_in(&folder);
    service
        .create("Formation en salle", content())
        .expect("création");

    let text = fs::read_to_string(presets_file(&folder)).expect("fichier");
    assert!(!text.contains("Tutoriel"));
    assert!(text.contains("Formation en salle"));

    let forged = serde_json::json!({
        "version": 1,
        "presets": [{ "name": "TUTORIEL", "content": content() }]
    });
    fs::write(presets_file(&folder), forged.to_string()).expect("fichier");
    let reloaded = FilePresetsStore::new(folder.0.clone()).load();
    assert_eq!(reloaded.book, PresetBook::default());
    assert!(reloaded.has_discarded);
}

/// Une doublure dont l'écriture échoue toujours (disque plein).
struct FullDisk;

impl PresetsStore for FullDisk {
    fn load(&self) -> LoadedPresets {
        LoadedPresets::default()
    }
    fn save(&self, _book: &PresetBook) -> io::Result<()> {
        Err(io::Error::other("disque plein"))
    }
}

// US-017 – Écriture impossible : message, préréglage non créé
#[test]
fn preset_is_not_created_when_the_file_cannot_be_written() {
    let service = PresetService::load(Arc::new(FullDisk));

    assert_eq!(
        service.create("Formation en salle", content()),
        Err(CreateError::NotSaved)
    );
    assert_eq!(service.names(), vec!["Tutoriel"]);
    assert!(!CreateError::NotSaved.message().contains("disque plein"));
}
