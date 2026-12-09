// Les caméras virtuelles (NVIDIA Broadcast…) ne figurent pas dans Media Foundation : elles s'inscrivent dans
// la catégorie DirectShow « caméras vidéo ». Cette lecture les ajoute à la liste des caméras. Elle se fait
// sur le fil de la liste, jamais sur le fil principal ; COM est initialisé pour ce fil, puis défait.

use windows::Win32::Media::DirectShow::ICreateDevEnum;
use windows::Win32::Media::MediaFoundation::{
    CLSID_SystemDeviceEnum, CLSID_VideoInputDeviceCategory,
};
use windows::Win32::System::Com::StructuredStorage::IPropertyBag;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    IBindCtx, IEnumMoniker, IErrorLog, IMoniker,
};
use windows::Win32::System::Variant::{VARIANT, VT_BSTR, VariantClear};

/// Les noms des caméras de la catégorie DirectShow, dans l'ordre de Windows (liste vide si la catégorie l'est).
pub fn read_camera_names() -> windows::core::Result<Vec<String>> {
    let _com = ComThread::enter();
    let Some(enumerator) = video_input_enumerator()? else {
        return Ok(Vec::new());
    };
    Ok(names_of(&enumerator))
}

/// L'énumérateur de la catégorie « caméras vidéo » ; `None` quand elle est vide (Windows ne renvoie rien).
fn video_input_enumerator() -> windows::core::Result<Option<IEnumMoniker>> {
    // SAFETY : création d'un objet COM du système, par son identifiant de classe.
    let dev_enum = unsafe {
        CoCreateInstance::<_, ICreateDevEnum>(&CLSID_SystemDeviceEnum, None, CLSCTX_INPROC_SERVER)?
    };
    let mut enumerator: Option<IEnumMoniker> = None;
    // SAFETY : `enumerator` reçoit un énumérateur, ou rien quand la catégorie est vide (S_FALSE).
    unsafe {
        dev_enum.CreateClassEnumerator(&CLSID_VideoInputDeviceCategory, &mut enumerator, 0)?;
    }
    Ok(enumerator)
}

/// Le nom de chaque caméra de l'énumérateur ; une caméra au nom illisible est sautée.
fn names_of(enumerator: &IEnumMoniker) -> Vec<String> {
    let mut names = Vec::new();
    loop {
        let mut slot: [Option<IMoniker>; 1] = [None];
        let mut fetched = 0_u32;
        // SAFETY : une case et son compteur, valides pendant l'appel ; Windows y range le moniker reçu.
        let result = unsafe { enumerator.Next(&mut slot, Some(&mut fetched as *mut u32)) };
        if result.is_err() || fetched == 0 {
            break;
        }
        if let Some(moniker) = slot[0].take() {
            names.extend(friendly_name(&moniker));
        }
    }
    names
}

/// Le nom affiché d'une caméra, lu dans ses propriétés (`FriendlyName`) ; `None` si Windows ne le donne pas.
fn friendly_name(moniker: &IMoniker) -> Option<String> {
    // SAFETY : sans contexte de liaison ni moniker parent ; l'objet de propriétés est rendu avec son interface.
    let bag = unsafe {
        moniker.BindToStorage::<_, _, IPropertyBag>(None::<&IBindCtx>, None::<&IMoniker>)
    }
    .ok()?;
    let mut variant = VARIANT::default();
    // SAFETY : clé constante ; `variant` reçoit une valeur qui doit être libérée par `VariantClear`.
    let read = unsafe {
        bag.Read(
            windows::core::w!("FriendlyName"),
            &mut variant,
            None::<&IErrorLog>,
        )
    };
    let name = if read.is_ok() {
        variant_text(&variant)
    } else {
        None
    };
    // SAFETY : libère la valeur reçue, une seule fois, après la copie du texte.
    let _ = unsafe { VariantClear(&mut variant) };
    name.filter(|name| !name.trim().is_empty())
}

/// Le texte d'une valeur de type BSTR ; une autre valeur n'a pas de texte.
fn variant_text(variant: &VARIANT) -> Option<String> {
    // SAFETY : l'union n'est lue qu'après le contrôle du type (`vt`) : c'est alors le champ `bstrVal`.
    unsafe {
        let value = &variant.Anonymous.Anonymous;
        if value.vt != VT_BSTR {
            return None;
        }
        Some(value.Anonymous.bstrVal.display().to_string())
    }
}

/// COM pour le fil appelant ; défait en sortant quand l'initialisation a réussi (S_FALSE compris).
struct ComThread {
    is_initialized: bool,
}

impl ComThread {
    fn enter() -> Self {
        // SAFETY : initialisation de COM pour ce fil ; `Drop` la défait.
        let is_initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        Self { is_initialized }
    }
}

impl Drop for ComThread {
    fn drop(&mut self) {
        // SAFETY : apparié à l'initialisation réussie faite dans `enter`.
        if self.is_initialized {
            unsafe { CoUninitialize() };
        }
    }
}
