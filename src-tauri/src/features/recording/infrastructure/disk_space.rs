// Espace libre du disque qui porte un dossier, tel que Windows le donne à la session du créateur,
// et seuils de la surveillance (réglables en développement seulement).

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::core::PCWSTR;

use crate::features::recording::DiskSpace;
use crate::features::recording::domain::recording_state::DiskLimits;

/// Variable de développement : un seul seuil en mégaoctets, pour le démarrage et l'arrêt.
/// Lue seulement dans une version de développement, jamais dans l'installeur.
#[cfg(debug_assertions)]
const THRESHOLD_VARIABLE: &str = "WOUZZ_DISK_THRESHOLD_MB";

/// Lecteur Windows de l'espace libre (`GetDiskFreeSpaceExW`).
pub struct VolumeDiskSpace;

impl DiskSpace for VolumeDiskSpace {
    fn free_bytes(&self, folder: &Path) -> Option<u64> {
        // Le dossier `Wouzz` n'existe pas encore au premier enregistrement : on mesure le disque
        // de son plus proche dossier existant.
        let existing = folder.ancestors().find(|ancestor| ancestor.is_dir())?;
        let wide: Vec<u16> = existing
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut free_for_creator = 0u64;
        // SAFETY : `wide` est une chaîne UTF-16 terminée par zéro, valide pendant l'appel ;
        // `free_for_creator` vit jusqu'au retour et les deux autres sorties sont absentes.
        unsafe {
            GetDiskFreeSpaceExW(
                PCWSTR(wide.as_ptr()),
                Some(&mut free_for_creator),
                None,
                None,
            )
        }
        .ok()?;
        Some(free_for_creator)
    }
}

/// Les seuils à appliquer : ceux du domaine, sauf réglage de développement.
pub fn configured_limits() -> DiskLimits {
    #[cfg(debug_assertions)]
    if let Some(limits) = limits_from_setting(std::env::var(THRESHOLD_VARIABLE).ok().as_deref()) {
        return limits;
    }
    DiskLimits::default()
}

/// Lit le réglage : un nombre entier de mégaoctets ; tout autre texte est ignoré.
#[cfg(any(debug_assertions, test))]
fn limits_from_setting(setting: Option<&str>) -> Option<DiskLimits> {
    let megabytes = setting?.trim().parse::<u64>().ok()?;
    Some(DiskLimits::uniform_megabytes(megabytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_is_read_in_megabytes() {
        assert_eq!(
            limits_from_setting(Some(" 200 ")),
            Some(DiskLimits::uniform_megabytes(200))
        );
    }

    #[test]
    fn missing_or_invalid_setting_is_ignored() {
        assert_eq!(limits_from_setting(None), None);
        assert_eq!(limits_from_setting(Some("beaucoup")), None);
        assert_eq!(limits_from_setting(Some("-5")), None);
    }

    #[test]
    fn free_space_of_an_existing_folder_is_known() {
        assert!(VolumeDiskSpace.free_bytes(&std::env::temp_dir()).is_some());
    }

    #[test]
    fn free_space_of_a_missing_folder_uses_its_closest_parent() {
        let missing = std::env::temp_dir()
            .join("wouzz-dossier-absent")
            .join("Wouzz");
        assert!(VolumeDiskSpace.free_bytes(&missing).is_some());
    }
}
