// Le drapeau « caché » d'un fichier de travail : invisible dans l'Explorateur pendant sa création.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, SetFileAttributesW,
};
use windows::core::PCWSTR;

/// Cache ou montre le fichier. Un échec est sans conséquence : le fichier reste simplement visible.
pub fn set_hidden(path: &Path, is_hidden: bool) {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let attributes = if is_hidden {
        FILE_ATTRIBUTE_HIDDEN
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    // SAFETY : chaîne UTF-16 terminée par zéro, valide pendant l'appel.
    let _ = unsafe { SetFileAttributesW(PCWSTR(wide.as_ptr()), attributes) };
}
