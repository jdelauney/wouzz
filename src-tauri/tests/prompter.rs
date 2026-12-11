// US-036 (@integration) : le texte et la position de lecture du prompteur gardés dans `prompter.json`, ses
// préférences dans `prompter-preferences.json`, la place de sa fenêtre dans `prompter-window.json`.
// Le dossier est un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use std::time::Instant;

use common::TempFolder;
use wouzz_lib::features::camera::domain::bubble_placement::WorkArea;
use wouzz_lib::features::input::domain::shortcut::{ShortcutAction, ShortcutMap};
use wouzz_lib::features::prompter::domain::prompter_document::{MAX_TEXT_CHARS, PrompterDocument};
use wouzz_lib::features::prompter::domain::prompter_geometry::{GeometryTracker, WindowGeometry};
use wouzz_lib::features::prompter::domain::prompter_playback::Granularity;
use wouzz_lib::features::prompter::domain::prompter_preferences::PrompterPreferences;
use wouzz_lib::features::prompter::domain::prompter_progress::PrompterProgress;
use wouzz_lib::features::prompter::infrastructure::prompter_geometry_store::FilePrompterGeometryStore;
use wouzz_lib::features::prompter::infrastructure::prompter_preferences_store::{
    FilePrompterPreferencesStore, PreferencesSaveError,
};
use wouzz_lib::features::prompter::infrastructure::prompter_store::{FilePrompterStore, SaveError};

fn document(text: &str) -> PrompterDocument {
    PrompterDocument {
        text: text.to_string(),
        progress: PrompterProgress::default(),
    }
}

// US-036-3 – Texte et position de lecture relus après un redémarrage
#[test]
fn text_and_progress_are_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let kept = PrompterDocument {
        text: "Bonjour ! Aujourd'hui, on crée une facture.".to_string(),
        progress: PrompterProgress {
            word_index: 3,
            context_snippet: vec!["on".into(), "crée".into(), "une".into()],
            context_offset: 1,
            section_title: "Intro".to_string(),
        },
    };
    FilePrompterStore::new(folder.0.clone())
        .save(&kept)
        .expect("écriture");

    // Un autre magasin sur le même dossier : le prochain lancement de Wouzz.
    let after_restart = FilePrompterStore::new(folder.0.clone()).load();

    assert_eq!(after_restart, kept);
}

// US-036-3 – Un ancien prompter.json (vitesse, taille, sans position) est relu sans perdre le texte
#[test]
fn old_file_with_speed_and_size_is_read_without_losing_the_text() {
    let folder = TempFolder::new();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    std::fs::write(
        folder.0.join("prompter.json"),
        r#"{"text":"Mon texte d'avant","speedWpm":160,"textSize":48}"#,
    )
    .expect("ancien fichier");

    let loaded = FilePrompterStore::new(folder.0.clone()).load();

    assert_eq!(loaded, document("Mon texte d'avant"));
}

// US-036-3 – Une position abîmée repart de zéro, le texte est gardé
#[test]
fn damaged_progress_goes_back_to_zero_and_the_text_is_kept() {
    let folder = TempFolder::new();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    std::fs::write(
        folder.0.join("prompter.json"),
        r#"{"text":"Mon texte","progress":{"wordIndex":-4,"contextSnippet":"?"}}"#,
    )
    .expect("fichier");

    let loaded = FilePrompterStore::new(folder.0.clone()).load();

    assert_eq!(loaded, document("Mon texte"));
}

// US-036-3 – Fichier absent ou abîmé : prompteur vide, fichier non écrasé
#[test]
fn missing_or_damaged_file_gives_the_origin_document_and_is_left_alone() {
    let folder = TempFolder::new();
    assert_eq!(
        FilePrompterStore::new(folder.0.clone()).load(),
        PrompterDocument::default()
    );

    std::fs::create_dir_all(&folder.0).expect("dossier");
    let path = folder.0.join("prompter.json");
    std::fs::write(&path, b"{ pas du json").expect("fichier abimé");

    assert_eq!(
        FilePrompterStore::new(folder.0.clone()).load(),
        PrompterDocument::default()
    );
    assert_eq!(std::fs::read(&path).expect("relecture"), b"{ pas du json");
}

// US-036-4 – Texte de 20 001 caractères refusé, l'ancien texte est gardé
#[test]
fn text_of_20001_characters_is_refused_and_the_old_text_is_kept() {
    let folder = TempFolder::new();
    let store = FilePrompterStore::new(folder.0.clone());
    let kept = document("Bonjour !");
    store.save(&kept).expect("écriture");

    let too_long = document(&"é".repeat(MAX_TEXT_CHARS + 1));
    let refused = store.save(&too_long);

    assert!(matches!(refused, Err(SaveError::Invalid(_))));
    assert_eq!(FilePrompterStore::new(folder.0.clone()).load(), kept);
}

// US-036-2 – Le raccourci du prompteur vaut Ctrl + Alt + Pavé 5 à l'origine, sans conflit
#[test]
fn the_prompter_shortcut_is_ctrl_alt_numpad_5_by_default_and_taken_by_no_other_action() {
    let action = ShortcutAction::PrompterPlayPause;
    assert_eq!(action.title(), "Prompteur : lire ou mettre en pause");
    assert_eq!(action.origin().label(), "Ctrl + Alt + Pavé 5");
    assert_eq!(ShortcutAction::ALL.iter().rev().nth(1), Some(&action));
    for other in ShortcutAction::ALL {
        assert!(other == action || other.origin() != action.origin());
    }
    assert_eq!(ShortcutMap::default().get(action), action.origin());
}

// Un fichier présent mais illisible (ici : un dossier à sa place, comme un verrou d'antivirus) ne doit pas
// laisser la première frappe écraser le texte : le prompteur est vide, les écritures sont refusées.
#[test]
fn unreadable_file_gives_the_origin_document_and_refuses_writes() {
    let folder = TempFolder::new();
    let path = folder.0.join("prompter.json");
    std::fs::create_dir_all(&path).expect("dossier à la place du fichier");
    let store = FilePrompterStore::new(folder.0.clone());

    assert_eq!(store.load(), PrompterDocument::default());
    let refused = store.save(&document("Nouveau texte"));

    assert!(matches!(refused, Err(SaveError::Write(_))));
    assert!(path.is_dir(), "l'élément présent n'a pas été remplacé");
}

// US-036-2 – « Revenir au début » : Ctrl + Alt + Début, en dernier, sans conflit
#[test]
fn the_restart_shortcut_is_ctrl_alt_home_by_default_and_taken_by_no_other_action() {
    let action = ShortcutAction::PrompterRestart;
    assert_eq!(action.title(), "Prompteur : revenir au début");
    assert_eq!(action.origin().label(), "Ctrl + Alt + Début");
    assert_eq!(ShortcutAction::ALL.last(), Some(&action));
    for other in ShortcutAction::ALL {
        assert!(other == action || other.origin() != action.origin());
    }
}

// US-036-7 – Préférences relues après un redémarrage
#[test]
fn preferences_are_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let mut chosen = PrompterPreferences::default();
    chosen.playback.granularity = Granularity::Karaoke;
    chosen.playback.wpm = 180.0;
    chosen.appearance.font_size = 60.0;
    chosen.appearance.window_opacity = 0.6;
    chosen.appearance.background_opacity = 0.3;
    chosen.appearance.text_opacity = 0.7;
    FilePrompterPreferencesStore::new(folder.0.clone())
        .save(&chosen)
        .expect("écriture");

    let after_restart = FilePrompterPreferencesStore::new(folder.0.clone()).load();

    assert_eq!(after_restart, chosen);
}

// US-036-7 – Valeur hors bornes refusée, les anciennes préférences sont gardées (vitesse 900, reste à 140)
#[test]
fn speed_of_900_is_refused_and_the_speed_stays_140() {
    let folder = TempFolder::new();
    let store = FilePrompterPreferencesStore::new(folder.0.clone());
    store
        .save(&PrompterPreferences::default())
        .expect("écriture");
    let mut wild = PrompterPreferences::default();
    wild.playback.wpm = 900.0;

    assert!(matches!(
        store.save(&wild),
        Err(PreferencesSaveError::Invalid(_))
    ));

    let after = FilePrompterPreferencesStore::new(folder.0.clone()).load();
    assert_eq!(after.playback.wpm, 140.0);
}

// US-036-7 – Autres valeurs hors bornes refusées, les anciennes préférences sont gardées
#[test]
fn out_of_bounds_preference_is_refused_and_the_old_ones_are_kept() {
    let folder = TempFolder::new();
    let store = FilePrompterPreferencesStore::new(folder.0.clone());
    let mut kept = PrompterPreferences::default();
    kept.appearance.font_size = 72.0;
    store.save(&kept).expect("écriture");

    for change in [
        (|p: &mut PrompterPreferences| p.appearance.font_size = 900.0) as fn(&mut _),
        |p| p.appearance.window_opacity = 0.1,
        |p| p.appearance.background_opacity = 1.1,
        |p| p.appearance.text_opacity = 0.1,
        |p| p.playback.wpm = f64::NAN,
        |p| p.appearance.background = "red;}".to_string(),
    ] {
        let mut wild = kept.clone();
        change(&mut wild);
        assert!(matches!(
            store.save(&wild),
            Err(PreferencesSaveError::Invalid(_))
        ));
    }

    assert_eq!(
        FilePrompterPreferencesStore::new(folder.0.clone()).load(),
        kept
    );
}

// US-036-7 – La page envoie un JSON libre : valeur hors bornes ou d'un mauvais type refusée
#[test]
fn untrusted_json_is_refused_with_a_clear_message() {
    let mut value = serde_json::to_value(PrompterPreferences::default()).expect("json");
    value["appearance"]["fontSize"] = 900.into();
    let refused = PrompterPreferences::from_untrusted(value).expect_err("hors bornes");
    assert!(refused.to_string().contains("Taille du texte"));

    let mut value = serde_json::to_value(PrompterPreferences::default()).expect("json");
    value["appearance"]["windowOpacity"] = 0.1.into();
    assert!(PrompterPreferences::from_untrusted(value).is_err());

    let mut value = serde_json::to_value(PrompterPreferences::default()).expect("json");
    value["appearance"]["windowOpacity"] = 0.6.into();
    assert!(PrompterPreferences::from_untrusted(value).is_ok());

    assert!(PrompterPreferences::from_untrusted("pas des préférences".into()).is_err());
}

// US-036-7 – Fichier de préférences abîmé : valeurs d'origine, fichier non écrasé
#[test]
fn damaged_preferences_file_gives_the_origin_and_is_left_alone() {
    let folder = TempFolder::new();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    let path = folder.0.join("prompter-preferences.json");
    std::fs::write(&path, b"{ pas du json").expect("fichier abimé");

    assert_eq!(
        FilePrompterPreferencesStore::new(folder.0.clone()).load(),
        PrompterPreferences::default()
    );
    assert_eq!(std::fs::read(&path).expect("relecture"), b"{ pas du json");
}

// US-036-7 – Fichier de préférences inaccessible : écritures refusées, rien d'écrasé
#[test]
fn unreadable_preferences_file_refuses_writes() {
    let folder = TempFolder::new();
    let path = folder.0.join("prompter-preferences.json");
    std::fs::create_dir_all(&path).expect("dossier à la place du fichier");
    let store = FilePrompterPreferencesStore::new(folder.0.clone());

    assert_eq!(store.load(), PrompterPreferences::default());

    assert!(matches!(
        store.save(&PrompterPreferences::default()),
        Err(PreferencesSaveError::Write(_))
    ));
    assert!(path.is_dir());
}

const SCREEN: WorkArea = WorkArea {
    left: 0,
    top: 0,
    width: 1920,
    height: 1040,
};
const MIN_SIZE: (u32, u32) = (360, 240);

// US-036-7 – Position et taille de la fenêtre relues après un redémarrage
#[test]
fn window_place_is_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let place = WindowGeometry {
        x: 120,
        y: 90,
        width: 1000,
        height: 520,
    };
    FilePrompterGeometryStore::new(folder.0.clone())
        .save(&place)
        .expect("écriture");

    let saved = FilePrompterGeometryStore::new(folder.0.clone()).load();

    assert_eq!(
        saved.and_then(|g| g.restored(&[SCREEN], MIN_SIZE)),
        Some(place)
    );
}

// US-036-7 – Écran disparu : la place gardée est abandonnée (la fenêtre reste au centre)
#[test]
fn place_on_a_vanished_screen_is_dropped() {
    let folder = TempFolder::new();
    let place = WindowGeometry {
        x: 2600,
        y: 90,
        width: 1000,
        height: 520,
    };
    let store = FilePrompterGeometryStore::new(folder.0.clone());
    store.save(&place).expect("écriture");

    let restored = store.load().and_then(|g| g.restored(&[SCREEN], MIN_SIZE));

    assert_eq!(restored, None);
}

// US-036-7 – La taille du plein écran n'est jamais gardée
#[test]
fn full_screen_size_is_never_kept() {
    let folder = TempFolder::new();
    let windowed = WindowGeometry {
        x: 120,
        y: 90,
        width: 1000,
        height: 520,
    };
    let mut tracker = GeometryTracker::default();
    tracker.note(windowed, false, Instant::now());
    tracker.note(
        WindowGeometry {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        },
        true,
        Instant::now(),
    );
    let store = FilePrompterGeometryStore::new(folder.0.clone());

    store
        .save(&tracker.last().expect("place"))
        .expect("écriture");

    assert_eq!(store.load(), Some(windowed));
}

// US-036-3 – Une position de lecture invalide repart de zéro, le texte est écrit quand même
#[test]
fn invalid_progress_is_reset_and_the_text_is_written_intact() {
    let folder = TempFolder::new();
    let store = FilePrompterStore::new(folder.0.clone());
    let page = serde_json::json!({
        "text": "Mon texte à ne jamais perdre",
        "progress": {
            "wordIndex": 2,
            "contextSnippet": ["a", "b"],
            "contextOffset": 0,
            "sectionTitle": "x".repeat(501),
        }
    });

    let document = PrompterDocument::from_page(page).expect("lu");
    store.save(&document).expect("écriture");

    let after = FilePrompterStore::new(folder.0.clone()).load();
    assert_eq!(after.text, "Mon texte à ne jamais perdre");
    assert_eq!(after.progress, PrompterProgress::default());
}

// US-036-3 – Même un document dont la position est mal formée garde son texte ; seul un texte trop long est refusé
#[test]
fn malformed_progress_from_the_page_keeps_the_text_and_only_a_long_text_is_refused() {
    let malformed = serde_json::json!({"text": "Bonjour", "progress": {"wordIndex": "x"}});
    assert_eq!(
        PrompterDocument::from_page(malformed).expect("lu"),
        document("Bonjour")
    );

    let too_long = serde_json::json!({"text": "é".repeat(MAX_TEXT_CHARS + 1)});
    assert!(PrompterDocument::from_page(too_long).is_err());
    assert!(PrompterDocument::from_page(serde_json::json!({"text": 3})).is_err());
}

// US-036-3 – Enregistrer un document dont la position est hors bornes écrit le texte et remet la position à zéro
#[test]
fn saving_a_document_with_out_of_bounds_progress_keeps_the_text() {
    let folder = TempFolder::new();
    let store = FilePrompterStore::new(folder.0.clone());
    let mut wild = document("Texte gardé");
    wild.progress.section_title = "t".repeat(501);

    store.save(&wild).expect("écriture");

    assert_eq!(store.load(), document("Texte gardé"));
}
