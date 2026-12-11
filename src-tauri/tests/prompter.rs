// US-036 (@integration) : le texte, la vitesse et la taille du prompteur gardés dans `prompter.json`.
// Le dossier est un dossier temporaire unique, supprimé à la fin de chaque test.

mod common;

use common::TempFolder;
use wouzz_lib::features::input::domain::shortcut::{ShortcutAction, ShortcutMap};
use wouzz_lib::features::prompter::domain::prompter_document::{MAX_TEXT_CHARS, PrompterDocument};
use wouzz_lib::features::prompter::infrastructure::prompter_store::{FilePrompterStore, SaveError};

fn document(text: &str, speed_wpm: u16, text_size: u16) -> PrompterDocument {
    PrompterDocument {
        text: text.to_string(),
        speed_wpm,
        text_size,
    }
}

// US-036-3 – Texte, vitesse et taille relus après un redémarrage
#[test]
fn text_speed_and_size_are_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let kept = document("Bonjour ! Aujourd'hui, on crée une facture.", 160, 48);
    FilePrompterStore::new(folder.0.clone())
        .save(&kept)
        .expect("écriture");

    // Un autre magasin sur le même dossier : le prochain lancement de Wouzz.
    let after_restart = FilePrompterStore::new(folder.0.clone()).load();

    assert_eq!(after_restart, kept);
}

// US-036-3 – Fichier absent ou abîmé : prompteur vide, vitesse 140, taille 40, fichier non écrasé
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
    let kept = document("Bonjour !", 140, 40);
    store.save(&kept).expect("écriture");

    let too_long = document(&"é".repeat(MAX_TEXT_CHARS + 1), 140, 40);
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
    assert_eq!(ShortcutAction::ALL.last(), Some(&action));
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
    let refused = store.save(&document("Nouveau texte", 140, 40));

    assert!(matches!(refused, Err(SaveError::Write(_))));
    assert!(path.is_dir(), "l'élément présent n'a pas été remplacé");
}
