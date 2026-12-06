// US-007 (@integration) : les réglages gardés dans `settings.json`. Le dossier est un dossier
// temporaire unique, supprimé à la fin de chaque test.

use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use wouzz_lib::features::settings::domain::presets::Preset;
use wouzz_lib::features::settings::infrastructure::settings_store::FileSettingsStore;
use wouzz_lib::features::settings::{Settings, SettingsService, SettingsStore};

static NEXT_FOLDER: AtomicU32 = AtomicU32::new(0);

/// Dossier temporaire propre à un test, nettoyé quand il sort de portée.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let id = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("wouzz-settings-{}-{id}", process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("settings.json")
    }

    fn write_raw(&self, bytes: &[u8]) {
        fs::create_dir_all(&self.0).expect("dossier de test");
        fs::write(self.file(), bytes).expect("fichier de test");
    }

    fn service(&self) -> SettingsService {
        SettingsService::load(Arc::new(FileSettingsStore::new(self.0.clone())))
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_first_launch_with_tutorial(service: &SettingsService) {
    assert!(service.is_onboarding_needed());
    assert_eq!(service.active_preset(), Preset::tutorial());
}

#[test]
fn us_007_2_relaunch_after_onboarding_shows_no_onboarding_and_keeps_tutorial() {
    let folder = TempFolder::new();
    folder.service().mark_onboarding_done().expect("écriture");

    let relaunched = folder.service();

    assert!(!relaunched.is_onboarding_needed());
    assert_eq!(relaunched.active_preset(), Preset::tutorial());
    assert!(!folder.0.join("settings.json.tmp").exists());
}

#[test]
fn first_launch_without_file_shows_onboarding_with_tutorial() {
    let folder = TempFolder::new();
    assert_first_launch_with_tutorial(&folder.service());
}

#[test]
fn unreadable_settings_restart_on_tutorial_without_crashing() {
    let damaged: [&[u8]; 6] = [
        b"n'importe quel texte",
        b"{\"version\": 1, \"onboarding_done\": tr",
        b"",
        b"\xff\xfe\x00\x80",
        b"{\"version\": 1, \"onboarding_done\": \"oui\", \"active_preset\": \"Tutoriel\"}",
        b"[]",
    ];
    for content in damaged {
        let folder = TempFolder::new();
        folder.write_raw(content);
        assert_first_launch_with_tutorial(&folder.service());
    }
}

#[test]
fn unknown_version_or_preset_restarts_on_defaults() {
    let unknown = [
        r#"{"version": 2, "onboarding_done": true, "active_preset": "Tutoriel"}"#,
        r#"{"version": 1, "onboarding_done": true, "active_preset": "Inconnu"}"#,
    ];
    for content in unknown {
        let folder = TempFolder::new();
        folder.write_raw(content.as_bytes());
        assert_first_launch_with_tutorial(&folder.service());
    }
}

#[test]
fn oversized_file_is_ignored() {
    let folder = TempFolder::new();
    folder.write_raw(&vec![b' '; 70 * 1024]);
    assert_eq!(
        FileSettingsStore::new(folder.0.clone()).load(),
        Settings::default()
    );
}
