// US-017 (@integration) : les préréglages du créateur, gardés dans `presets.json` à part des réglages.
// Le dossier est un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use std::fs;
use std::io;
use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::CaptionOption;
use wouzz_lib::features::overlay::{Effect, EffectsState};
use wouzz_lib::features::recording::SystemSoundOption;
use wouzz_lib::features::settings::domain::appearance::{
    Appearance, PaletteColor, Section, Setting, SettingValue, SpotlightAppearance,
};
use wouzz_lib::features::settings::domain::appearance_state::AppearanceState;
use wouzz_lib::features::settings::domain::preset_book::{
    EffectSwitches, LoadedPresets, PresetBook, PresetContent, PresetError, PresetsStore,
};
use wouzz_lib::features::settings::domain::presets::Preset;
use wouzz_lib::features::settings::infrastructure::presets_store::FilePresetsStore;
use wouzz_lib::features::settings::preset_live::LiveSettings;
use wouzz_lib::features::settings::preset_service::{
    PresetAction, PresetActionError, PresetService,
};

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

fn refused(error: PresetError) -> Result<(), PresetActionError> {
    Err(PresetActionError::Refused(error))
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
        Err(PresetActionError::NotSaved(PresetAction::Create))
    );
    assert_eq!(service.names(), vec!["Tutoriel"]);
    assert!(
        !PresetActionError::NotSaved(PresetAction::Create)
            .message()
            .contains("disque plein")
    );
}

/// Les réglages en vie au départ : ceux de « Tutoriel », sans bulle caméra, son du PC ni sous-titres.
fn live_tutorial() -> LiveSettings {
    let effects = EffectsState::new();
    effects.set_switch(Effect::Spotlight, false);
    effects.set_switch(Effect::Camera, false);
    LiveSettings {
        effects,
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: AppearanceState::new(Appearance::tutorial()),
    }
}

// US-017-2 – Choisir un préréglage change tous ses réglages, et il reste actif à la relance
#[test]
fn choosing_a_preset_applies_every_one_of_its_settings() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    presets
        .create("Formation en salle", content())
        .expect("création");
    let live = live_tutorial();
    live.captions.set(true);

    let applied = presets.choose("Formation en salle", &settings, &live, true);

    assert_eq!(applied, Some(content()));
    // La bulle caméra est suivie par le panneau : tout le reste est déjà posé.
    let mut expected = content();
    expected.effects.camera = false;
    assert_eq!(live.read(), expected);
    assert!(!presets.is_modified(&live));
    let relaunched = folder.service();
    assert_eq!(relaunched.active_preset_name(), "Formation en salle");
    assert!(!relaunched.is_preset_modified());
    assert_eq!(
        relaunched.appearance_state().current(),
        content().appearance
    );
    assert_eq!(presets.choose("Disparu", &settings, &live, true), None);
    assert_eq!(settings.active_preset_name(), "Formation en salle");

    // Sans le modèle, les sous-titres ne s'allument pas : la case reste décochée.
    let mut with_captions = content();
    with_captions.captions = true;
    presets
        .create("Avec sous-titres", with_captions)
        .expect("création");
    presets.choose("Avec sous-titres", &settings, &live, false);
    assert!(!live.captions.is_enabled());
    presets.choose("Avec sous-titres", &settings, &live, true);
    assert!(live.captions.is_enabled());

    presets.choose("Tutoriel", &settings, &live, true);
    assert!(live.read().effects.ring);
    assert!(!live.read().effects.spotlight && !live.system_sound.is_enabled());
}

// US-017-2 – Un réglage changé lève « modifié » ; « Mettre à jour » l'enregistre et le baisse
#[test]
fn modified_flag_is_raised_by_a_change_then_lowered_by_the_update() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    presets
        .create("Formation en salle", content())
        .expect("création");
    let live = live_tutorial();
    presets.choose("Formation en salle", &settings, &live, true);

    live.appearance
        .apply(Setting::RingSize, &SettingValue::Number(32))
        .expect("réglage");
    assert!(presets.is_modified(&live));
    presets.keep_modified_flag(&settings, &live);
    assert!(
        folder.service().is_preset_modified(),
        "gardé pour la relance"
    );

    presets
        .update_active(&settings, &live)
        .expect("mise à jour");
    assert!(!presets.is_modified(&live));
    assert!(!folder.service().is_preset_modified());
    let reloaded = FilePresetsStore::new(folder.0.clone()).load();
    assert_eq!(reloaded.book.customs()[0].content.appearance.ring.size, 32);
    assert_eq!(
        reloaded.book.customs()[0].content.effects,
        content().effects
    );

    // Un interrupteur changé lève aussi « modifié » ; le remettre le baisse.
    live.effects.set_switch(Effect::Ring, true);
    assert!(presets.is_modified(&live));
    live.effects.set_switch(Effect::Ring, false);
    assert!(!presets.is_modified(&live));

    // « Tutoriel » ne se met pas à jour : refusé, rien n'est écrit.
    presets.choose("Tutoriel", &settings, &live, true);
    live.appearance
        .apply(Setting::RingSize, &SettingValue::Number(32))
        .expect("réglage");
    assert_eq!(
        presets.update_active(&settings, &live),
        refused(PresetError::Protected)
    );
    assert!(presets.is_modified(&live));
    let written = fs::read_to_string(presets_file(&folder)).expect("fichier");
    assert!(!written.contains("Tutoriel"));
}

// US-017-2 – Après une relance, « Mettre à jour » garde la bulle caméra et le son du PC tant qu'ils ne sont pas changés
#[test]
fn update_after_relaunch_keeps_camera_and_system_sound_until_they_are_changed() {
    let folder = TempFolder::new();
    let mut custom = content();
    custom.effects.camera = true;
    service_in(&folder)
        .create("Bulle", custom)
        .expect("création");
    let settings = folder.service();
    service_in(&folder).choose("Bulle", &settings, &live_tutorial(), true);

    // Relance : la règle de lancement coupe la bulle caméra et le son du PC.
    let relaunched_settings = folder.service();
    let presets = service_in(&folder);
    presets.settle_active(&relaunched_settings);
    let live = LiveSettings {
        effects: EffectsState::new(),
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: AppearanceState::new(content().appearance),
    };
    presets.begin(&relaunched_settings, &live);
    assert!(
        !presets.is_modified(&live),
        "la bulle caméra et le son du PC non touchés ne comptent pas"
    );

    live.appearance
        .apply(Setting::RingSize, &SettingValue::Number(32))
        .expect("réglage");
    assert!(presets.is_modified(&live));
    presets
        .update_active(&relaunched_settings, &live)
        .expect("mise à jour");

    let saved = service_in(&folder)
        .content_of("Bulle")
        .expect("préréglage gardé");
    assert!(saved.effects.camera && saved.system_sound);
    assert_eq!(saved.appearance.ring.size, 32);
    assert!(!presets.is_modified(&live));
}

// US-017-2 – « Rétablir » une rubrique suit le préréglage actif
#[test]
fn reset_follows_the_active_preset() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    let mut custom = content();
    custom.appearance.ring.size = 80;
    presets.create("Grand anneau", custom).expect("création");
    let live = live_tutorial();

    assert_eq!(presets.reset_source(&settings), Appearance::tutorial());
    presets.choose("Grand anneau", &settings, &live, true);
    live.appearance
        .apply(Setting::RingSize, &SettingValue::Number(30))
        .expect("réglage");
    live.appearance
        .apply(Setting::SpotlightRadius, &SettingValue::Number(300))
        .expect("réglage");

    let source = presets.reset_source(&settings);
    let restored = live.appearance.reset_to(Section::Ring, &source);

    assert_eq!(restored.ring.size, 80);
    assert_eq!(
        restored.spotlight.radius, 300,
        "les autres rubriques ne bougent pas"
    );
}

// US-017-2 – Préréglage actif introuvable au lancement : « Tutoriel »
#[test]
fn missing_active_preset_gives_tutorial_at_launch() {
    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version":1,"onboarding_done":true,"active_preset":"Disparu","preset_modified":true,"appearance":{"ring":{"size":80}}}"#,
    );
    let settings = folder.service();
    assert_eq!(
        settings.active_preset_name(),
        "Disparu",
        "le nom est lu tel quel"
    );

    let active = service_in(&folder).settle_active(&settings);

    assert_eq!(active, Preset::tutorial().content());
    assert_eq!(settings.active_preset_name(), "Tutoriel");
    assert!(!settings.is_preset_modified());
    assert_eq!(
        settings.appearance_state().current(),
        Appearance::tutorial()
    );
    let relaunched = folder.service();
    assert_eq!(relaunched.active_preset_name(), "Tutoriel");
    assert!(!relaunched.is_onboarding_needed());
}

// US-017-2 – Un préréglage actif qui existe encore est gardé au lancement
#[test]
fn existing_active_preset_is_kept_at_launch() {
    let folder = TempFolder::new();
    let presets = service_in(&folder);
    presets
        .create("Formation en salle", content())
        .expect("création");
    let settings = folder.service();
    presets.choose("Formation en salle", &settings, &live_tutorial(), true);

    let relaunched_settings = folder.service();
    let relaunched = service_in(&folder);
    assert_eq!(relaunched.settle_active(&relaunched_settings), content());
    assert_eq!(
        relaunched_settings.active_preset_name(),
        "Formation en salle"
    );
}

// US-017-3 – Renommer en un nom pris est refusé et l'ancien nom reste ; renommer l'actif le garde actif
#[test]
fn rename_is_refused_when_the_name_is_taken_and_keeps_the_active_preset() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    presets
        .create("Formation en salle", content())
        .expect("création");
    presets.create("Atelier", content()).expect("création");
    presets.choose("Formation en salle", &settings, &live_tutorial(), true);

    assert_eq!(
        presets.rename("Formation en salle", "  ATELIER ", &settings),
        refused(PresetError::NameTaken)
    );
    assert_eq!(
        presets.rename("Formation en salle", "tutoriel", &settings),
        refused(PresetError::NameTaken)
    );
    assert_eq!(
        presets.rename("Formation en salle", "   ", &settings),
        refused(PresetError::EmptyName)
    );
    assert_eq!(
        presets.rename("Disparu", "Autre", &settings),
        refused(PresetError::NotFound)
    );
    assert_eq!(
        presets.names(),
        vec!["Tutoriel", "Formation en salle", "Atelier"]
    );
    assert_eq!(settings.active_preset_name(), "Formation en salle");

    // Seules les majuscules changent : c'est le même préréglage, pas un nom pris.
    presets
        .rename("Atelier", "atelier", &settings)
        .expect("majuscules");
    // Le préréglage actif renommé reste actif, sous son nouveau nom, aussi dans settings.json.
    presets
        .rename("Formation en salle", "  Formation ", &settings)
        .expect("renommage");

    assert_eq!(presets.names(), vec!["Tutoriel", "Formation", "atelier"]);
    assert_eq!(settings.active_preset_name(), "Formation");
    assert_eq!(folder.service().active_preset_name(), "Formation");
    assert_eq!(service_in(&folder).content_of("Formation"), Some(content()));
    assert_eq!(service_in(&folder).content_of("Formation en salle"), None);
}

// US-017-3 – Supprimer l'actif rend « Tutoriel » actif, sans « modifié » ; supprimer un autre ne change rien
#[test]
fn deleting_the_active_preset_gives_tutorial_back() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);
    presets
        .create("Formation en salle", content())
        .expect("création");
    presets.create("Atelier", content()).expect("création");
    let live = live_tutorial();
    presets.choose("Formation en salle", &settings, &live, true);

    assert_eq!(presets.delete("Atelier", &settings), Ok(false));
    assert_eq!(settings.active_preset_name(), "Formation en salle");

    // Le cœur dit que l'actif a disparu ; l'appelant choisit alors « Tutoriel ».
    assert_eq!(presets.delete("Formation en salle", &settings), Ok(true));
    presets.choose("Tutoriel", &settings, &live, true);

    assert_eq!(presets.names(), vec!["Tutoriel"]);
    assert_eq!(settings.active_preset_name(), "Tutoriel");
    assert_eq!(live.read(), Preset::tutorial().content());
    assert!(!presets.is_modified(&live));
    assert_eq!(folder.service().active_preset_name(), "Tutoriel");
    assert!(
        service_in(&folder)
            .content_of("Formation en salle")
            .is_none()
    );
    assert_eq!(
        presets.delete("Formation en salle", &settings),
        refused_with(PresetError::NotFound)
    );
}

// US-017-3 – « Tutoriel » ne se renomme ni ne se supprime ; rien n'est écrit
#[test]
fn tutorial_can_neither_be_renamed_nor_deleted() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = service_in(&folder);

    assert_eq!(
        presets.rename("Tutoriel", "Autre", &settings),
        refused(PresetError::Protected)
    );
    assert_eq!(
        presets.delete("Tutoriel", &settings),
        refused_with(PresetError::Protected)
    );
    assert_eq!(presets.names(), vec!["Tutoriel"]);
    assert_eq!(settings.active_preset_name(), "Tutoriel");
    assert!(!presets_file(&folder).exists());
}

/// Une doublure qui garde une liste d'un préréglage mais dont l'écriture échoue toujours.
struct FullDiskWithOnePreset;

impl PresetsStore for FullDiskWithOnePreset {
    fn load(&self) -> LoadedPresets {
        let mut book = PresetBook::default();
        book.create("Formation en salle", content())
            .expect("création");
        LoadedPresets {
            book,
            has_discarded: false,
        }
    }
    fn save(&self, _book: &PresetBook) -> io::Result<()> {
        Err(io::Error::other("disque plein"))
    }
}

// US-017 – Écriture impossible : ni renommage ni suppression, l'ancien nom reste (actif compris)
#[test]
fn rename_and_delete_change_nothing_when_the_file_cannot_be_written() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = PresetService::load(Arc::new(FullDiskWithOnePreset));
    presets.choose("Formation en salle", &settings, &live_tutorial(), true);

    assert_eq!(
        presets.rename("Formation en salle", "Formation", &settings),
        Err(PresetActionError::NotSaved(PresetAction::Rename))
    );
    assert_eq!(
        presets.delete("Formation en salle", &settings),
        Err(PresetActionError::NotSaved(PresetAction::Delete))
    );
    assert_eq!(presets.names(), vec!["Tutoriel", "Formation en salle"]);
    assert_eq!(settings.active_preset_name(), "Formation en salle");
}

// US-017 – Fichier non lu au lancement : écriture gardée, message sans parler de disque
#[test]
fn unread_presets_file_is_never_overwritten_and_the_message_says_so() {
    let folder = TempFolder::new();
    // Un dossier à la place du fichier : la lecture échoue sans être « absente » ni « abîmée ».
    fs::create_dir_all(presets_file(&folder)).expect("dossier de test");
    let presets = service_in(&folder);

    assert_eq!(
        presets.create("Formation en salle", content()),
        Err(PresetActionError::NotRead)
    );
    assert!(!PresetActionError::NotRead.message().contains("disque"));
    assert!(presets_file(&folder).is_dir());
}

fn refused_with<T>(error: PresetError) -> Result<T, PresetActionError> {
    Err(PresetActionError::Refused(error))
}
