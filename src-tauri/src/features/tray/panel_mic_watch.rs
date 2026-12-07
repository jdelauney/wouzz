// Ce que le panneau fait du micro tant qu'il est ouvert : la jauge du niveau du micro choisi, et la
// liste des micros relue chaque seconde (un micro branché ou débranché apparaît ou disparaît seul).
// Tout vit sur un fil à part, que le panneau arrête en se cachant : rien ici ne tourne panneau fermé,
// et le micro n'est jamais gardé ouvert pour rien (voyant de confidentialité de Windows).
//
// Règles tenues, contre les gels de l'US-027 : aucun appel WASAPI ni COM sur le fil principal (ce
// fichier n'appelle que des fils à part), `start` et `stop` ne bloquent jamais, un seul fil à la fois
// (rouvrir le panneau arrête le précédent), et la jauge se coupe dès qu'un enregistrement démarre.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use super::panel_toggles::Publish;
use crate::features::recording::MicrophoneOption;
use crate::features::recording::infrastructure::mic_level::{MicCheckEvent, MicLevelMeter};
use crate::features::recording::infrastructure::microphone_list::MicrophoneList;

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
        let spawned = thread::Builder::new()
            .name("panel-mic-watch".to_string())
            .spawn(move || run(&parts, &thread_stop));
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

fn run(parts: &MicWatchParts, stop: &AtomicBool) {
    let mut meter: Option<RunningMeter> = None;
    let mut tick = 0_u32;
    while !stop.load(Ordering::Acquire) {
        sync_meter(parts, stop, &mut meter);
        // Liste changée (micro branché ou débranché) : la jauge repart, qu'elle ait perdu son micro ou non.
        if tick.is_multiple_of(TICKS_PER_LIST_READ) && refresh_list(parts, stop) {
            meter = None;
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
    let choice = parts.option.choice();
    let wanted_id = choice.id().map(str::to_owned);
    let should_run = !stop.load(Ordering::Acquire) && !(parts.is_microphone_in_use)();
    if !should_run {
        if meter.take().is_some() {
            (parts.send_level)(0.0);
        }
        return;
    }
    if meter
        .as_ref()
        .is_some_and(|running| running.microphone_id == wanted_id)
    {
        return;
    }
    // L'ancienne jauge tombe ici, avant que la nouvelle ne prenne le micro.
    *meter = None;
    let send_level = Arc::clone(&parts.send_level);
    let started = MicLevelMeter::start_for(choice, move |event| {
        if let MicCheckEvent::Level { level } = event {
            send_level(level);
        }
    });
    match started {
        Ok(started) => {
            *meter = Some(RunningMeter {
                microphone_id: wanted_id,
                _meter: started,
            });
        }
        Err(reason) => eprintln!("panneau de l'icône : {reason}"),
    }
}

/// Relit la liste (WASAPI, COM : sur ce fil seulement) ; republie seulement si elle a changé, et le dit.
fn refresh_list(parts: &MicWatchParts, stop: &AtomicBool) -> bool {
    let devices = parts.list.list();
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
