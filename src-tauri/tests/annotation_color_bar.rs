// US-035 (@integration) : changer la couleur des annotations depuis la barre d'enregistrement. La règle
// d'accès (étiquette de fenêtre + état d'enregistrement) et le chemin « choix → réglages gardés →
// relecture » sont testés sans fenêtre. Le dossier est un dossier temporaire unique, supprimé à la fin.

mod common;

use std::sync::Arc;

use common::TempFolder;
use wouzz_lib::features::captions::CaptionOption;
use wouzz_lib::features::overlay::EffectsState;
use wouzz_lib::features::recording::SystemSoundOption;
use wouzz_lib::features::settings::SettingsService;
use wouzz_lib::features::settings::domain::appearance::PaletteColor;
use wouzz_lib::features::settings::infrastructure::appearance_commands::{
    change_color_from, check_color_change_allowed, choose_annotation_color,
};
use wouzz_lib::features::settings::infrastructure::presets_store::FilePresetsStore;
use wouzz_lib::features::settings::preset_live::LiveSettings;
use wouzz_lib::features::settings::preset_service::PresetService;

fn color_of(settings: &SettingsService) -> PaletteColor {
    settings.appearance_state().current().annotations.color
}

fn live_of(settings: &SettingsService) -> LiveSettings {
    LiveSettings {
        effects: EffectsState::new(),
        system_sound: SystemSoundOption::default(),
        captions: CaptionOption::new(false),
        appearance: settings.appearance_state(),
    }
}

// US-035-1 – Choix du Bleu accepté pendant un enregistrement
#[test]
fn blue_is_accepted_from_the_bar_while_recording() {
    let folder = TempFolder::new();
    let settings = folder.service();
    assert_eq!(color_of(&settings), PaletteColor::Rouge);

    assert_eq!(check_color_change_allowed("recording-bar", true), Ok(()));
    choose_annotation_color(&settings, "bleu").expect("choix du Bleu");

    assert_eq!(color_of(&settings), PaletteColor::Bleu);
    assert!(
        choose_annotation_color(&settings, "fuchsia").is_err(),
        "une couleur hors palette est refusée"
    );
    assert_eq!(color_of(&settings), PaletteColor::Bleu);
}

// US-035-4 – Bleu choisi depuis la barre : relu dans les réglages
#[test]
fn blue_chosen_in_the_bar_is_read_back_in_the_settings() {
    let folder = TempFolder::new();
    let settings = folder.service();
    let presets = PresetService::load(Arc::new(FilePresetsStore::new(folder.0.clone())));
    let live = live_of(&settings);
    presets.begin(&settings, &live);
    assert!(!presets.is_modified(&live));

    choose_annotation_color(&settings, "bleu").expect("choix du Bleu");
    presets.keep_modified_flag(&settings, &live);

    let reread = folder.service();
    assert_eq!(color_of(&reread), PaletteColor::Bleu);
    assert!(
        reread.is_preset_modified(),
        "le préréglage passe « (modifié) »"
    );
}

// US-035-4 – Une autre fenêtre ne peut pas changer la couleur pendant l'enregistrement
#[test]
fn another_window_cannot_change_the_color_while_recording() {
    let folder = TempFolder::new();
    let settings = folder.service();

    assert!(check_color_change_allowed("countdown", true).is_err());
    assert!(check_color_change_allowed("panel", false).is_err());
    assert!(
        check_color_change_allowed("settings", true).is_err(),
        "les Réglages restent fermés pendant un enregistrement"
    );
    assert_eq!(check_color_change_allowed("settings", false), Ok(()));

    // Le chemin complet de la commande : refus avant tout choix, la couleur reste Rouge.
    assert!(change_color_from("countdown", true, &settings, "bleu").is_err());
    assert_eq!(color_of(&settings), PaletteColor::Rouge);
    assert!(change_color_from("recording-bar", true, &settings, "bleu").is_ok());
    assert_eq!(color_of(&settings), PaletteColor::Bleu);
}
