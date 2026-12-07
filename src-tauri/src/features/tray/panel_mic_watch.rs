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

/// Ce que le fil lit et envoie ; les tests le remplissent de doublures.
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
