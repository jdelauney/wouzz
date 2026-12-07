// Aides communes aux tests d'intégration : un dossier temporaire unique par test, supprimé à la
// fin. Chaque fichier de test n'en utilise qu'une partie.
#![allow(dead_code)]

pub mod finish_support;

use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use wouzz_lib::features::settings::SettingsService;
use wouzz_lib::features::settings::infrastructure::settings_store::FileSettingsStore;

static NEXT_FOLDER: AtomicU32 = AtomicU32::new(0);

/// Dossier temporaire propre à un test, nettoyé quand il sort de portée.
pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new() -> Self {
        let id = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("wouzz-test-{}-{id}", process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }

    pub fn file(&self) -> PathBuf {
        self.0.join("settings.json")
    }

    pub fn write_raw(&self, bytes: &[u8]) {
        fs::create_dir_all(&self.0).expect("dossier de test");
        fs::write(self.file(), bytes).expect("fichier de test");
    }

    pub fn service(&self) -> SettingsService {
        SettingsService::load(Arc::new(FileSettingsStore::new(self.0.clone())))
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
