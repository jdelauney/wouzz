// Ce que le panneau fait du micro tant qu'il est ouvert : la jauge du niveau du micro choisi, et la
// liste des micros relue chaque seconde (un micro branché ou débranché apparaît ou disparaît seul).
// Tout vit sur un fil à part, que le panneau arrête en se cachant : rien ici ne tourne panneau fermé,
// et le micro n'est jamais gardé ouvert pour rien (voyant de confidentialité de Windows).
//
// Règles tenues, contre les gels de l'US-027 : aucun appel WASAPI ni COM sur le fil principal (ce
// fichier n'appelle que des fils à part), `start` et `stop` ne bloquent jamais, un seul fil de
// surveillance à la fois (rouvrir le panneau arrête le précédent), une seule lecture de la liste à la
// fois, et la jauge se coupe dès qu'un enregistrement démarre.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use super::panel_toggles::Publish;
use crate::features::recording::infrastructure::mic_level::{MicCheckEvent, MicLevelMeter};
use crate::features::recording::infrastructure::microphone_list::MicrophoneList;
use crate::features::recording::{MicrophoneChoice, MicrophoneEntry, MicrophoneOption};

/// Pas du fil : il vérifie l'arrêt, le choix du micro et l'enregistrement à chaque pas.
const TICK: Duration = Duration::from_millis(100);
/// La liste se relit toutes les 10 pas, soit chaque seconde.
const TICKS_PER_LIST_READ: u32 = 10;

/// Ce que le fil lit et envoie ; les tests (`mod tests`) le remplissent de doublures.
pub(super) struct MicWatchParts {
    pub option: MicrophoneOption,
    pub list: Arc<dyn MicrophoneList>,
    /// Republie l'instantané du panneau (la liste a changé).
    pub publish: Publish,
    /// Le micro est-il pris (démarrage, enregistrement) ? La jauge le lâche alors.
    pub is_microphone_in_use: Arc<dyn Fn() -> bool + Send + Sync>,
    /// Envoie un niveau (0 à 1) à la page, par un événement léger : jamais l'instantané entier.
    pub send_level: Arc<dyn Fn(f32) + Send + Sync>,
}

/// La surveillance du panneau ouvert : au plus une en marche.
#[derive(Default)]
pub struct PanelMicWatch {
    /// Le drapeau d'arrêt de la surveillance en cours.
    running: Mutex<Option<Arc<AtomicBool>>>,
    /// Vrai pendant une lecture de la liste, quelle que soit la surveillance qui l'a lancée : une lecture
    /// bloquée qui traîne après la fermeture du panneau n'est pas doublée par une autre.
    reading: Arc<AtomicBool>,
}

impl PanelMicWatch {
    /// (Re)démarre : la surveillance précédente est arrêtée d'abord, il n'y en a jamais deux.
    pub(super) fn start(&self, parts: MicWatchParts) {
        let stop = Arc::new(AtomicBool::new(false));
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(previous) = running.replace(Arc::clone(&stop)) {
            previous.store(true, Ordering::Release);
        }
        let thread_stop = Arc::clone(&stop);
        let thread_reading = Arc::clone(&self.reading);
        let spawned = thread::Builder::new()
            .name("panel-mic-watch".to_string())
            .spawn(move || run(&parts, &thread_stop, &thread_reading));
        if let Err(error) = spawned {
            *running = None;
            eprintln!("panneau de l'icône : fil du micro impossible ({error})");
        }
    }

    /// Demande l'arrêt ; ne bloque jamais (le fil se ferme seul en un pas).
    pub fn stop(&self) {
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(stop) = running.take() {
            stop.store(true, Ordering::Release);
        }
    }
}

/// La jauge en marche et le micro qu'elle écoute (`None` : le micro par défaut).
struct RunningMeter {
    microphone_id: Option<String>,
    // Fermée en tombant : le fil de la jauge se ferme seul.
    _meter: MicLevelMeter,
}

/// La liste en cours de lecture : son résultat arrive par ce canal.
type PendingList = Receiver<Vec<MicrophoneEntry>>;

/// Rend la place de lecture en tombant, y compris si la lecture échoue.
struct ReadingMark(Arc<AtomicBool>);

impl Drop for ReadingMark {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn run(parts: &MicWatchParts, stop: &AtomicBool, reading: &Arc<AtomicBool>) {
    let mut meter: Option<RunningMeter> = None;
    let mut pending: Option<PendingList> = None;
    let mut tick = 0_u32;
    while !stop.load(Ordering::Acquire) {
        sync_meter(parts, stop, &mut meter);
        // Le fil de surveillance reste libre : la lecture part sur son propre fil, le résultat revient ici.
        if pending.is_none() && tick.is_multiple_of(TICKS_PER_LIST_READ) {
            pending = start_list_read(parts, reading);
        }
        if let Some(devices) = take_finished_list(&mut pending) {
            // Liste changée (micro branché ou débranché) : la jauge repart, qu'elle ait perdu son micro ou non.
            if apply_list(parts, stop, devices) {
                meter = None;
            }
        }
        tick = tick.wrapping_add(1);
        thread::sleep(TICK);
    }
    // Panneau caché : la jauge se ferme, et la page repart de zéro à la prochaine ouverture.
    drop(meter);
    (parts.send_level)(0.0);
}

/// La jauge suit le micro choisi : démarrée si elle manque, relancée si le choix a changé, coupée
/// dès qu'un enregistrement prend le micro.
fn sync_meter(parts: &MicWatchParts, stop: &AtomicBool, meter: &mut Option<RunningMeter>) {
    let should_run = !stop.load(Ordering::Acquire) && !(parts.is_microphone_in_use)();
    if !should_run {
        if meter.take().is_some() {
            (parts.send_level)(0.0);
        }
        return;
    }
    let choice = parts.option.choice();
    let wanted_id = choice.id().map(str::to_owned);
    if meter
        .as_ref()
        .is_some_and(|running| running.microphone_id == wanted_id)
    {
        return;
    }
    // L'ancienne jauge tombe ici, avant que la nouvelle ne prenne le micro.
    *meter = None;
    *meter = start_meter(parts, choice, wanted_id);
}

/// Démarre la jauge sur le micro donné ; `None` si le micro refuse de s'ouvrir (la raison est écrite).
fn start_meter(
    parts: &MicWatchParts,
    choice: MicrophoneChoice,
    microphone_id: Option<String>,
) -> Option<RunningMeter> {
    let send_level = Arc::clone(&parts.send_level);
    let started = MicLevelMeter::start_for(choice, move |event| {
        if let MicCheckEvent::Level { level } = event {
            send_level(level);
        }
    });
    match started {
        Ok(started) => Some(RunningMeter {
            microphone_id,
            _meter: started,
        }),
        Err(reason) => {
            eprintln!("panneau de l'icône : {reason}");
            None
        }
    }
}

/// Lance la lecture de la liste sur un fil court (WASAPI, COM : jamais sur le fil principal), si aucune
/// autre lecture ne tourne. Le fil ne fait que déposer le résultat dans le canal : si la surveillance
/// s'est arrêtée entre-temps, le récepteur est parti et le résultat se perd sans rien publier.
fn start_list_read(parts: &MicWatchParts, reading: &Arc<AtomicBool>) -> Option<PendingList> {
    if reading
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return None;
    }
    let mark = ReadingMark(Arc::clone(reading));
    let list = Arc::clone(&parts.list);
    let (sender, receiver) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("panel-mic-list".to_string())
        .spawn(move || {
            // Garde la place de lecture jusqu'à la fin de ce fil, même si la lecture échoue.
            let _mark = mark;
            let _ = sender.send(list.list());
        });
    match spawned {
        Ok(_) => Some(receiver),
        Err(error) => {
            eprintln!("panneau de l'icône : lecture du micro impossible ({error})");
            None
        }
    }
}

/// Rend la liste si sa lecture est finie, et libère la place pour la suivante. Un fil de lecture
/// tombé sans résultat est abandonné : la lecture suivante le remplace.
fn take_finished_list(pending: &mut Option<PendingList>) -> Option<Vec<MicrophoneEntry>> {
    let receiver = pending.as_ref()?;
    match receiver.try_recv() {
        Ok(devices) => {
            *pending = None;
            Some(devices)
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            *pending = None;
            None
        }
    }
}

/// Dépose la liste lue et la republie si elle a changé ; rend `true` si elle a changé. Seul le fil de
/// surveillance publie, et seulement panneau ouvert.
fn apply_list(parts: &MicWatchParts, stop: &AtomicBool, devices: Vec<MicrophoneEntry>) -> bool {
    // Le panneau s'est caché pendant la lecture : rien n'est déposé ni envoyé.
    if stop.load(Ordering::Acquire) {
        return false;
    }
    let has_changed = parts.option.replace_devices(devices);
    if has_changed {
        (parts.publish)();
    }
    has_changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    /// Délai maximal d'une attente : au-delà, le test échoue au lieu de bloquer.
    const WAIT_LIMIT: Duration = Duration::from_secs(5);

    fn entry(id: &str, name: &str) -> MicrophoneEntry {
        MicrophoneEntry {
            id: id.to_string(),
            name: name.to_string(),
        }
    }

    /// Une liste qui ne répond qu'une fois le test la libère (elle répond seule après `WAIT_LIMIT`).
    struct GatedList {
        release: Mutex<mpsc::Receiver<()>>,
        devices: Vec<MicrophoneEntry>,
    }

    impl MicrophoneList for GatedList {
        fn list(&self) -> Vec<MicrophoneEntry> {
            let release = self.release.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = release.recv_timeout(WAIT_LIMIT);
            self.devices.clone()
        }
    }

    /// Une liste en panne : sa lecture panique.
    struct PanickingList;

    impl MicrophoneList for PanickingList {
        fn list(&self) -> Vec<MicrophoneEntry> {
            panic!("liste en panne (test)");
        }
    }

    /// Une liste vide, pour les essais qui n'appellent pas la lecture.
    struct NoDevices;

    impl MicrophoneList for NoDevices {
        fn list(&self) -> Vec<MicrophoneEntry> {
            Vec::new()
        }
    }

    /// Les pièces du fil, avec un compteur des publications du panneau.
    fn make_parts(list: Arc<dyn MicrophoneList>) -> (MicWatchParts, Arc<AtomicUsize>) {
        let publishes = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&publishes);
        let parts = MicWatchParts {
            option: MicrophoneOption::default(),
            list,
            publish: Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
            is_microphone_in_use: Arc::new(|| false),
            send_level: Arc::new(|_: f32| {}),
        };
        (parts, publishes)
    }

    /// Attend qu'une condition soit vraie, sans dépasser `WAIT_LIMIT`.
    fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
        let deadline = Instant::now() + WAIT_LIMIT;
        while !condition() {
            assert!(Instant::now() < deadline, "délai dépassé : {what}");
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// Attend la fin de la lecture en cours et rend la liste (`None` si la lecture a échoué).
    fn wait_for_list(pending: &mut Option<PendingList>) -> Option<Vec<MicrophoneEntry>> {
        let mut result = None;
        wait_until("fin de la lecture de la liste", || {
            result = take_finished_list(pending);
            pending.is_none()
        });
        result
    }

    fn is_reading(reading: &Arc<AtomicBool>) -> bool {
        reading.load(Ordering::Acquire)
    }

    #[test]
    fn second_list_read_is_refused_while_the_first_runs() {
        let (release, gate) = mpsc::channel();
        let list = GatedList {
            release: Mutex::new(gate),
            devices: vec![entry("usb-1", "Rode NT-USB")],
        };
        let (parts, _) = make_parts(Arc::new(list));
        let reading = Arc::new(AtomicBool::new(false));

        let mut first = start_list_read(&parts, &reading);
        assert!(first.is_some(), "la première lecture part");
        assert!(
            start_list_read(&parts, &reading).is_none(),
            "une seconde lecture est refusée tant que la première tourne"
        );

        release.send(()).expect("la liste attend encore");
        assert_eq!(
            wait_for_list(&mut first),
            Some(vec![entry("usb-1", "Rode NT-USB")])
        );
        wait_until("place de lecture rendue", || !is_reading(&reading));

        // Une fois la première finie, la lecture suivante part.
        let mut second = start_list_read(&parts, &reading);
        assert!(second.is_some(), "la lecture suivante part");
        release.send(()).expect("la liste attend encore");
        assert_eq!(
            wait_for_list(&mut second),
            Some(vec![entry("usb-1", "Rode NT-USB")])
        );
    }

    #[test]
    fn reading_is_released_after_a_normal_read_and_after_a_panic() {
        let (release, gate) = mpsc::channel();
        let list = GatedList {
            release: Mutex::new(gate),
            devices: vec![entry("usb-1", "Rode NT-USB")],
        };
        let (normal_parts, _) = make_parts(Arc::new(list));
        let reading = Arc::new(AtomicBool::new(false));

        let mut pending = start_list_read(&normal_parts, &reading);
        release.send(()).expect("la liste attend encore");
        assert_eq!(
            wait_for_list(&mut pending),
            Some(vec![entry("usb-1", "Rode NT-USB")])
        );
        wait_until("place rendue après une lecture normale", || {
            !is_reading(&reading)
        });

        let (panic_parts, _) = make_parts(Arc::new(PanickingList));
        let mut pending = start_list_read(&panic_parts, &reading);
        assert!(pending.is_some(), "la lecture qui panique part");
        assert_eq!(
            wait_for_list(&mut pending),
            None,
            "une lecture en panne ne rend aucune liste"
        );
        wait_until("place rendue après une panique", || !is_reading(&reading));
    }

    #[test]
    fn nothing_is_published_once_stop_is_requested() {
        let (release, gate) = mpsc::channel();
        let list = GatedList {
            release: Mutex::new(gate),
            devices: vec![entry("usb-1", "Rode NT-USB")],
        };
        let (parts, publishes) = make_parts(Arc::new(list));
        let reading = Arc::new(AtomicBool::new(false));
        let stop = AtomicBool::new(false);

        let mut pending = start_list_read(&parts, &reading);
        // Le panneau se cache pendant la lecture : le résultat arrive quand même.
        stop.store(true, Ordering::Release);
        release.send(()).expect("la liste attend encore");
        let devices = wait_for_list(&mut pending).expect("la liste est lue");

        assert!(
            !apply_list(&parts, &stop, devices),
            "rien n'est déposé ni rendu"
        );
        assert_eq!(publishes.load(Ordering::SeqCst), 0, "rien n'est publié");
        assert!(
            parts.option.devices().is_empty(),
            "la liste n'est pas déposée"
        );
    }

    #[test]
    fn list_is_published_once_when_the_panel_is_open() {
        // Témoin : sans arrêt demandé, le même résultat est déposé et publié.
        let (parts, publishes) = make_parts(Arc::new(NoDevices));
        let stop = AtomicBool::new(false);

        assert!(apply_list(
            &parts,
            &stop,
            vec![entry("usb-1", "Rode NT-USB")]
        ));
        assert_eq!(publishes.load(Ordering::SeqCst), 1, "publié une fois");
        assert_eq!(parts.option.devices(), vec![entry("usb-1", "Rode NT-USB")]);
    }
}
