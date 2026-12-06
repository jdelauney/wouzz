// Lecture du clavier dans la disposition active (AZERTY, QWERTY…) pour le hook clavier : état des
// modificateurs, caractère d'une touche seule (règles des raccourcis) et caractère réellement
// produit avec Maj, AltGr ou majuscules verrouillées (texte tapé). Aucune écriture, aucun journal :
// ces fonctions lisent des tables et l'état du clavier, rien d'autre.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, HKL, MAPVK_VK_TO_CHAR, MapVirtualKeyExW,
    ToUnicodeEx, VIRTUAL_KEY, VK_CAPITAL, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LWIN, VK_MENU,
    VK_RCONTROL, VK_RMENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::features::input::domain::key_display_rules::HeldModifiers;

/// Drapeau de `ToUnicodeEx` (Windows 10 1607+) : ne pas modifier l'état du clavier (touches mortes).
const KEEP_KEYBOARD_STATE: u32 = 0x4;

/// État « enfoncée » d'une touche dans le tableau de `ToUnicodeEx` (bit de poids fort).
const KEY_DOWN_FLAG: u8 = 0x80;

/// Bit de poids fort de `MapVirtualKeyExW` : la touche est une touche morte (accent à venir).
const DEAD_KEY_FLAG: u32 = 0x8000_0000;

pub fn is_held(key: VIRTUAL_KEY) -> bool {
    // SAFETY : appel Win32 sans pointeur ; le bit de poids fort (nombre négatif) dit « enfoncée ».
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

/// Disposition du clavier de l'application au premier plan (AZERTY, QWERTY…).
fn foreground_layout() -> HKL {
    // SAFETY : appels Win32 sans pointeur à garder ; sans fenêtre au premier plan, le fil 0 désigne
    // le fil courant.
    unsafe {
        let thread_id = GetWindowThreadProcessId(GetForegroundWindow(), None);
        GetKeyboardLayout(thread_id)
    }
}

/// Caractère de la touche dans la disposition du clavier de l'application au premier plan
/// (AZERTY, QWERTY…), sans modificateur. Lecture dans une table : sans effet sur les accents à venir.
pub fn layout_character(virtual_key: u32) -> Option<char> {
    // SAFETY : appel Win32 qui ne garde aucun pointeur ; la disposition vient de `foreground_layout`.
    let mapped =
        unsafe { MapVirtualKeyExW(virtual_key, MAPVK_VK_TO_CHAR, Some(foreground_layout())) };
    char::from_u32(mapped & !DEAD_KEY_FLAG).filter(|character| *character != '\0')
}

/// Caractère que la touche produit avec les modificateurs tenus (Maj, AltGr, majuscules
/// verrouillées). Un seul caractère : touche morte (accent à venir) et séquences multiples donnent `None`.
pub fn typed_character(virtual_key: u32, scan_code: u32) -> Option<char> {
    let state = modifier_key_state();
    let mut buffer = [0u16; 8];
    // SAFETY : `state` et `buffer` vivent pendant l'appel et ont la taille attendue ; le drapeau
    // laisse intact l'état des touches mortes de l'application.
    let count = unsafe {
        ToUnicodeEx(
            virtual_key,
            scan_code,
            &state,
            &mut buffer,
            KEEP_KEYBOARD_STATE,
            Some(foreground_layout()),
        )
    };
    if count != 1 {
        return None;
    }
    char::from_u32(u32::from(buffer[0]))
}

/// Tableau d'état du clavier pour `ToUnicodeEx`. `GetKeyboardState` ne dirait rien de juste dans
/// un hook bas niveau (l'état du fil n'est pas encore à jour) : on le remplit depuis l'état réel.
fn modifier_key_state() -> [u8; 256] {
    let mut state = [0u8; 256];
    let held = [
        (VK_SHIFT, is_held(VK_SHIFT)),
        (VK_CONTROL, is_held(VK_LCONTROL) || is_held(VK_RCONTROL)),
        (VK_MENU, is_held(VK_LMENU) || is_held(VK_RMENU)),
    ];
    for (key, is_down) in held {
        if is_down {
            state[usize::from(key.0)] = KEY_DOWN_FLAG;
        }
    }
    // SAFETY : appel Win32 sans pointeur ; le bit de poids faible dit « verrouillée ».
    let caps_lock_on = unsafe { GetKeyState(i32::from(VK_CAPITAL.0)) } & 1 != 0;
    state[usize::from(VK_CAPITAL.0)] = u8::from(caps_lock_on);
    state
}

/// Modificateurs tenus à cet instant, gauche et droite séparés (c'est ainsi qu'on reconnaît AltGr).
pub fn read_held_modifiers() -> HeldModifiers {
    HeldModifiers {
        left_ctrl: is_held(VK_LCONTROL),
        right_ctrl: is_held(VK_RCONTROL),
        left_alt: is_held(VK_LMENU),
        right_alt: is_held(VK_RMENU),
        shift: is_held(VK_SHIFT),
        win: is_held(VK_LWIN) || is_held(VK_RWIN),
    }
}
