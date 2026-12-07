// Les caméras branchées, lues par Media Foundation (`MFEnumDeviceSources`) : leur nom affiché, le même
// que celui que la WebView de la bulle voit (`enumerateDevices`, à un suffixe « (046d:0825) » près).
// L'énumération passe par COM et peut être lente : elle ne se lance jamais sur le fil principal, mais
// sur un fil à part (`list_cameras_off_main_thread`).

use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFAttributes, MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MFCreateAttributes, MFEnumDeviceSources,
};
use windows::Win32::System::Com::CoTaskMemFree;

use crate::features::captions::infrastructure::media_session::MediaSession;

/// Les noms des caméras branchées, dans l'ordre de Windows, sans doublon (deux caméras de même nom
/// se confondent : c'est la première que la bulle prend, limite connue). Liste vide si Windows ne
/// répond pas : la rubrique n'offre alors que la caméra par défaut.
pub fn list_camera_names() -> Vec<String> {
    match read_camera_names() {
        Ok(names) => without_duplicates(names),
        Err(error) => {
            eprintln!("caméra : liste des caméras impossible ({error})");
            Vec::new()
        }
    }
}

/// Lit la liste sur un fil du pool de Tauri, jamais sur le fil principal.
pub async fn list_cameras_off_main_thread() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(list_camera_names)
        .await
        .unwrap_or_default()
}

fn without_duplicates(names: Vec<String>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::with_capacity(names.len());
    for name in names {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

fn read_camera_names() -> windows::core::Result<Vec<String>> {
    // COM et Media Foundation pour ce fil ; défaits en sortant (COM seulement).
    let _session = MediaSession::start()?;
    let mut attributes: Option<IMFAttributes> = None;
    // SAFETY : `attributes` reçoit un objet COM créé par Media Foundation.
    unsafe { MFCreateAttributes(&mut attributes, 1)? };
    let attributes = attributes
        .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_POINTER))?;
    // SAFETY : clé et valeur sont des constantes valides de Media Foundation.
    unsafe {
        attributes.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?;
    }
    let mut devices: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0_u32;
    // SAFETY : Media Foundation alloue le tableau (`CoTaskMemAlloc`) de `count` éléments ; il est libéré plus bas.
    unsafe { MFEnumDeviceSources(&attributes, &mut devices, &mut count)? };
    if devices.is_null() {
        return Ok(Vec::new());
    }
    // SAFETY : `devices` pointe sur `count` éléments valides, propriété de cette fonction jusqu'au `CoTaskMemFree`.
    let activates = unsafe { std::slice::from_raw_parts_mut(devices, count as usize) };
    // Chaque élément est pris (`take`) puis lâché : sa référence COM est rendue ; ensuite le tableau l'est.
    let names = activates
        .iter_mut()
        .filter_map(Option::take)
        .filter_map(|activate| friendly_name(&activate))
        .collect();
    // SAFETY : tableau alloué par Media Foundation, libéré une seule fois ; ses éléments sont déjà lâchés.
    unsafe { CoTaskMemFree(Some(devices.cast_const().cast())) };
    Ok(names)
}

/// Le nom affiché d'une caméra ; une caméra dont le nom se lit mal est absente de la liste.
fn friendly_name(activate: &IMFActivate) -> Option<String> {
    let mut raw = windows::core::PWSTR::null();
    let mut length = 0_u32;
    // SAFETY : Media Foundation alloue la chaîne ; elle est copiée puis libérée juste après.
    unsafe {
        activate
            .GetAllocatedString(&MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME, &mut raw, &mut length)
            .ok()?;
    }
    // SAFETY : `raw` est une chaîne UTF-16 terminée par zéro, valide jusqu'au `CoTaskMemFree`.
    let name = unsafe { raw.to_string() }.ok();
    // SAFETY : mémoire allouée par Media Foundation, libérée une seule fois, après la copie.
    unsafe { CoTaskMemFree(Some(raw.0.cast_const().cast())) };
    name.filter(|name| !name.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_cameras_with_the_same_name_are_listed_once() {
        let names = vec![
            "Caméra USB Lumo".to_string(),
            "Caméra intégrée".to_string(),
            "Caméra USB Lumo".to_string(),
        ];
        assert_eq!(
            without_duplicates(names),
            vec!["Caméra USB Lumo".to_string(), "Caméra intégrée".to_string()]
        );
    }
}
