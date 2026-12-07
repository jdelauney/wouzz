// L'adaptateur Windows de `FolderPicker` : la boîte « Choisir un dossier » (`IFileOpenDialog` avec
// `FOS_PICKFOLDERS`), et l'essai d'écriture qui précède l'acceptation d'un dossier.
//
// La boîte est modale et bloquante : elle s'ouvre sur un fil à part (COM initialisé en STA sur ce fil),
// jamais sur le fil principal de Tauri ni dans une commande synchrone. Une seule boîte à la fois
// (`FolderPickerGate`). Le chemin vient de la boîte, jamais de la page.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog,
    IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
};
use windows::core::{BOOL, HRESULT, w};

use crate::features::recording::infrastructure::capture_protection::capture_protection_enabled;
use crate::features::settings::domain::video_folder_choice::{
    FolderPicker, FolderRefused, PickFailed, choose_folder,
};

/// `HRESULT_FROM_WIN32(ERROR_CANCELLED)` : ce que `Show` rend quand la personne annule.
const CANCELLED: HRESULT = HRESULT(0x8007_04C7_u32 as i32);

/// Une seule boîte « Choisir un dossier » à la fois : un second appel est refusé, sans attente.
#[derive(Clone, Default)]
pub struct FolderPickerGate {
    is_open: Arc<AtomicBool>,
}

/// La place tenue par la boîte ouverte ; rendue quand ce garde est lâché, même si la boîte échoue.
pub struct OpenDialogGuard(Arc<AtomicBool>);

impl FolderPickerGate {
    pub fn try_open(&self) -> Option<OpenDialogGuard> {
        self.is_open
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| OpenDialogGuard(Arc::clone(&self.is_open)))
    }
}

impl Drop for OpenDialogGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Pause entre deux recherches des fenêtres de la boîte : assez courte pour la protéger avant qu'elle
/// ne soit dessinée à l'écran de façon utile, assez longue pour ne pas peser sur le processeur.
const CAPTURE_WATCH_INTERVAL: Duration = Duration::from_millis(15);

/// Garde la boîte hors de la capture pendant qu'elle est ouverte. Un fil de surveillance cherche, sur
/// le fil de la boîte, ses fenêtres de premier niveau et les protège. À la fin de la garde, le fil de
/// surveillance est arrêté et attendu : aucune fenêtre n'est protégée après la boîte.
struct CaptureShield {
    stop: Arc<AtomicBool>,
    watcher: Option<JoinHandle<()>>,
}

impl CaptureShield {
    /// `Err` si le fil de surveillance ne peut pas démarrer : la boîte ne doit alors pas s'ouvrir non protégée.
    fn start(dialog_thread: u32) -> std::io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let watcher_stop = Arc::clone(&stop);
        let watcher = std::thread::Builder::new()
            .name("boite-capture".to_string())
            .spawn(move || watch_dialog_windows(dialog_thread, &watcher_stop))?;
        Ok(Self {
            stop,
            watcher: Some(watcher),
        })
    }
}

impl Drop for CaptureShield {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(watcher) = self.watcher.take() {
            let _ = watcher.join();
        }
    }
}

/// Les fenêtres vues par le fil de surveillance. Une fenêtre déjà protégée n'est plus traitée.
#[derive(Default)]
struct SeenWindows {
    /// Poignées vues à la passe précédente : déjà protégées.
    known: HashSet<isize>,
    /// Poignées vues pendant la passe en cours.
    current: HashSet<isize>,
}

/// Tant que `stop` n'est pas levé, exclut de la capture toutes les fenêtres du fil de la boîte. Chaque
/// fenêtre n'est protégée et journalisée qu'à sa première apparition.
fn watch_dialog_windows(dialog_thread: u32, stop: &AtomicBool) {
    let mut seen = SeenWindows::default();
    while !stop.load(Ordering::Acquire) {
        // SAFETY : le rappel reçoit l'adresse de `seen`, vivante pendant toute l'énumération, sur ce même fil.
        let param = LPARAM(std::ptr::addr_of_mut!(seen) as isize);
        let _ = unsafe { EnumThreadWindows(dialog_thread, Some(protect_window), param) };
        // Les fenêtres fermées entre deux passes sortent de la liste : leur poignée peut être réutilisée.
        seen.known = std::mem::take(&mut seen.current);
        std::thread::sleep(CAPTURE_WATCH_INTERVAL);
    }
}

/// Une fenêtre du fil de la boîte : exclue de la capture (même protection que le menu de l'icône).
unsafe extern "system" fn protect_window(window: HWND, param: LPARAM) -> BOOL {
    // SAFETY : `param` est l'adresse de `SeenWindows` posée par `watch_dialog_windows` pour cette énumération.
    let seen = unsafe { &mut *(param.0 as *mut SeenWindows) };
    let handle = window.0 as isize;
    seen.current.insert(handle);
    if seen.known.contains(&handle) {
        return BOOL(1);
    }
    if capture_protection_enabled() {
        // SAFETY : fenêtre de notre processus, le fil de la boîte appartient à Wouzz.
        if let Err(error) = unsafe { SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE) } {
            // Seule la raison technique est journalisée.
            eprintln!("boîte « Choisir un dossier » non protégée de la capture : {error}");
        }
    }
    BOOL(1)
}

/// La boîte de Windows. À appeler sur un fil dont COM est initialisé en STA (voir `choose_on_own_thread`).
pub struct WindowsFolderPicker;

impl FolderPicker for WindowsFolderPicker {
    fn pick(&self, owner: Option<isize>) -> Result<Option<PathBuf>, PickFailed> {
        // La boîte ne doit jamais entrer dans une vidéo : protégée dès sa création, ou pas ouverte.
        // SAFETY : appelée sur le fil de la boîte, qui est le seul à l'afficher.
        let dialog_thread = unsafe { GetCurrentThreadId() };
        let _shield = CaptureShield::start(dialog_thread).map_err(|error| {
            eprintln!(
                "réglages : boîte « Choisir un dossier » non protégée de la capture : {error}"
            );
            PickFailed
        })?;
        // SAFETY : appelée sur un fil COM en STA, qui reste en vie pendant toute la boîte.
        unsafe { show_dialog(owner) }.map_err(|error| {
            eprintln!("réglages : boîte « Choisir un dossier » : {error}");
            PickFailed
        })
    }
}

/// SAFETY : le fil appelant a initialisé COM en STA.
unsafe fn show_dialog(owner: Option<isize>) -> windows::core::Result<Option<PathBuf>> {
    // SAFETY : voir la règle de la fonction ; les objets COM sont locaux et libérés en sortant.
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let options = dialog.GetOptions()?;
        dialog.SetOptions(
            options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR,
        )?;
        dialog.SetTitle(w!("Choisir le dossier des vidéos"))?;
        let owner = owner.map(|handle| HWND(handle as *mut _));
        match dialog.Show(owner) {
            Ok(()) => {}
            // Annuler n'est pas une erreur : rien ne change.
            Err(error) if error.code() == CANCELLED => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        let item = dialog.GetResult()?;
        let raw = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = raw.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(raw.0.cast_const().cast()));
        Ok(path)
    }
}

/// Ouvre la boîte sur un fil à part, puis vérifie le dossier choisi. Le fil dépose son résultat dans
/// le canal et rend la place de la boîte (`guard`) en se terminant.
pub fn choose_on_own_thread(
    owner: Option<isize>,
    guard: OpenDialogGuard,
) -> tauri::async_runtime::Receiver<Result<Option<PathBuf>, FolderRefused>> {
    let (sender, receiver) = tauri::async_runtime::channel(1);
    std::thread::spawn(move || {
        let _guard = guard;
        // SAFETY : COM en STA pour ce fil seulement, défait en fin de fil si l'initialisation a réussi.
        let is_initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let result = choose_folder(&WindowsFolderPicker, owner, can_write_in);
        if is_initialized {
            // SAFETY : apparié à l'initialisation ci-dessus ; tous les objets COM sont déjà libérés.
            unsafe { CoUninitialize() };
        }
        let _ = sender.blocking_send(result);
    });
    receiver
}

/// L'essai d'écriture : un fichier temporaire créé dans le dossier, écrit, puis effacé. Faux si le
/// dossier n'existe pas, n'est pas un dossier, ou refuse l'écriture (lecture seule, droits).
pub fn can_write_in(folder: &Path) -> bool {
    if !folder.is_dir() {
        return false;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let probe = folder.join(format!(".wouzz-essai-{}-{stamp}.tmp", std::process::id()));
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .and_then(|mut file| file.write_all(b"essai"));
    // Effacé même si l'écriture a échoué : rien ne reste dans le dossier de la personne.
    let _ = fs::remove_file(&probe);
    written.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("wouzz-picker-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("dossier temporaire");
        folder
    }

    #[test]
    fn a_writable_folder_passes_the_test_and_nothing_is_left_behind() {
        let folder = temp_folder("ok");
        assert!(can_write_in(&folder));
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_missing_folder_or_a_file_does_not_pass() {
        let folder = temp_folder("absent");
        assert!(!can_write_in(&folder.join("n-existe-pas")));
        let file = folder.join("fichier.txt");
        fs::write(&file, b"x").unwrap();
        assert!(!can_write_in(&file));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn capture_shield_stops_its_watcher_when_dropped() {
        // SAFETY : lecture de l'identifiant du fil de test ; la garde se termine avant le retour du test.
        let thread = unsafe { GetCurrentThreadId() };
        let shield = CaptureShield::start(thread).expect("fil de surveillance");
        drop(shield);
    }

    #[test]
    fn only_one_dialog_can_be_open_at_a_time() {
        let gate = FolderPickerGate::default();
        let first = gate.try_open();
        assert!(first.is_some());
        assert!(gate.try_open().is_none());
        drop(first);
        assert!(gate.try_open().is_some());
    }
}
