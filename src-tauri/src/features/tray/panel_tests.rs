// Tests des chemins du panneau : chaque case, et chaque changement venu du raccourci ou de la barre,
// publie l'instantané. Les dépendances sont fausses (pas de fenêtre, pas de caméra, pas d'enregistrement
// réel) et l'envoi garde les instantanés. Les actions qui lancent un fil (case « Enregistrer » du
// panneau, barre) s'arrêtent à ce fil ; leur corps, le même appel que le fil fait, est testé.

use std::sync::{Arc, Mutex};

use super::panel_state::{PanelAction, PanelController, PanelSink, PanelSnapshot, PanelView};
use super::panel_toggles::{PanelDeps, Publish};
use super::recording_actions::RecordingOp;
use crate::features::overlay::Effect;
use crate::features::recording::{
    MicrophoneEntry, MicrophoneOption, ScreenTarget, StopAction, ToggleOutcome,
};

/// Ce que les fausses dépendances tiennent : ce que le panneau montre, et ce qu'on leur a demandé.
#[derive(Default)]
struct FakeState {
    effects: bool,
    ring: bool,
    click_effects: bool,
    key_display: bool,
    spotlight: bool,
    typing: bool,
    system_sound: bool,
    captions: bool,
    camera_enabled: bool,
    camera_busy: bool,
    panel_open: bool,
    recording: bool,
    paused: bool,
    ops: Vec<RecordingOp>,
    settings_opens: usize,
    settings_closes: usize,
    tray_refreshes: usize,
    watches: usize,
    microphone: MicrophoneOption,
    plugged_microphones: Vec<MicrophoneEntry>,
    microphone_saves: usize,
    chosen_presets: Vec<String>,
}

#[derive(Default)]
struct FakeDeps(Mutex<FakeState>);

impl FakeDeps {
    fn state(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.0.lock().unwrap()
    }
}

fn flip(flag: &mut bool) {
    *flag = !*flag;
}

impl PanelDeps for FakeDeps {
    fn view(&self) -> PanelView {
        let s = self.state();
        let microphone = s.microphone.state();
        PanelView {
            snapshot: PanelSnapshot {
                effects_active: s.effects,
                ring_enabled: s.ring,
                click_effects_enabled: s.click_effects,
                key_display_enabled: s.key_display,
                spotlight_enabled: s.spotlight,
                is_recording: s.recording,
                is_paused: s.paused,
                typing_enabled: s.typing,
                system_sound_enabled: s.system_sound,
                captions_enabled: s.captions,
                camera_enabled: s.camera_enabled,
            },
            camera_busy: s.camera_busy,
            microphones: microphone.devices.clone(),
            microphones_loaded: microphone.is_loaded,
            microphone_id: microphone.choice.id().map(str::to_owned),
            microphone_name: microphone.choice.entry().map(|entry| entry.name.clone()),
            microphone_missing: microphone.is_choice_missing(),
            presets: vec!["Tutoriel".to_string()],
            active_preset: "Tutoriel".to_string(),
            preset_modified: false,
        }
    }

    fn camera_busy(&self) -> bool {
        self.state().camera_busy
    }

    fn toggle_effects(&self, _publish: Publish) {
        flip(&mut self.state().effects);
    }

    fn toggle_effect(&self, effect: Effect) {
        let mut s = self.state();
        match effect {
            Effect::Ring => flip(&mut s.ring),
            Effect::ClickEffects => flip(&mut s.click_effects),
            Effect::KeyDisplay => flip(&mut s.key_display),
            Effect::Spotlight => flip(&mut s.spotlight),
            Effect::Camera => flip(&mut s.camera_enabled),
        }
    }

    fn toggle_typing(&self) {
        flip(&mut self.state().typing);
    }

    fn toggle_system_sound(&self) {
        flip(&mut self.state().system_sound);
    }

    fn toggle_captions(&self, _publish: Publish) {
        flip(&mut self.state().captions);
    }

    fn toggle_camera(&self, _publish: Publish) {
        flip(&mut self.state().camera_enabled);
    }

    fn choose_microphone(&self, id: Option<&str>) -> bool {
        let mut s = self.state();
        let accepted = s.microphone.choose(id).is_ok();
        s.microphone_saves += usize::from(accepted);
        accepted
    }

    /// La liste « arrive » tout de suite : la doublure ne lance pas de fil.
    fn refresh_microphones(&self, publish: Publish) {
        let state = self.state();
        state
            .microphone
            .replace_devices(state.plugged_microphones.clone());
        drop(state);
        publish();
    }

    fn start_microphone_watch(&self, publish: Publish) {
        // La doublure ne lance pas de fil : la liste arrive comme à une relecture.
        self.refresh_microphones(publish);
    }

    fn stop_microphone_watch(&self) {}

    fn close_panel_for_recording(&self) -> Option<Option<ScreenTarget>> {
        let mut s = self.state();
        if !s.panel_open {
            return None;
        }
        s.panel_open = false;
        Some(None)
    }

    fn open_settings(&self) {
        self.state().settings_opens += 1;
    }

    fn close_settings(&self) {
        self.state().settings_closes += 1;
    }

    /// Un appui qui n'a pas lieu d'être (arrêter sans enregistrement, démarrer pendant un enregistrement) rend `Busy`.
    fn run_recording(&self, op: RecordingOp) -> ToggleOutcome {
        let mut s = self.state();
        s.ops.push(op);
        let is_recording = s.recording;
        match op {
            RecordingOp::Toggle | RecordingOp::ToggleOn(_) if !is_recording => {
                s.recording = true;
                ToggleOutcome::Started
            }
            RecordingOp::Stop | RecordingOp::StopWhenFree if is_recording => {
                s.recording = false;
                ToggleOutcome::Stopped
            }
            RecordingOp::TogglePause | RecordingOp::Pause if is_recording => {
                flip(&mut s.paused);
                ToggleOutcome::Paused
            }
            RecordingOp::Resume => {
                s.paused = false;
                ToggleOutcome::Resumed
            }
            _ => ToggleOutcome::Busy,
        }
    }

    fn refresh_tray(&self, _outcome: &ToggleOutcome) {
        self.state().tray_refreshes += 1;
    }

    fn watch_recording(&self, _stop: StopAction) {
        self.state().watches += 1;
    }

    fn quit(&self) {}

    fn apply_preset(&self, name: &str, _publish: Publish) -> bool {
        self.state().chosen_presets.push(name.to_string());
        name == "Tutoriel"
    }
}

/// L'envoi faux : garde chaque instantané envoyé, dans l'ordre.
#[derive(Default)]
struct RecordingSink(Mutex<Vec<PanelView>>);

impl PanelSink for RecordingSink {
    fn send(&self, view: PanelView) {
        self.0.lock().unwrap().push(view);
    }
}

/// Un contrôleur de test : le panneau est ouvert au départ, rien n'a été envoyé.
fn setup() -> (Arc<FakeDeps>, Arc<RecordingSink>, PanelController) {
    let deps = Arc::new(FakeDeps::default());
    deps.state().panel_open = true;
    let sink = Arc::new(RecordingSink::default());
    let controller = PanelController::new(deps.clone(), sink.clone());
    (deps, sink, controller)
}

/// Le dernier instantané envoyé ; le test échoue si rien n'a été envoyé.
fn last_sent(sink: &RecordingSink) -> PanelView {
    sink.0
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("un instantané envoyé")
}

fn sent_count(sink: &RecordingSink) -> usize {
    sink.0.lock().unwrap().len()
}

#[test]
fn choosing_a_preset_asks_the_core_then_publishes_even_when_it_is_gone() {
    let (deps, sink, controller) = setup();
    assert!(controller.choose_preset("Tutoriel"));
    assert_eq!(sent_count(&sink), 1);
    assert!(!controller.choose_preset("Supprimé"));
    assert_eq!(sent_count(&sink), 2, "l'état réel est republié");
    assert_eq!(deps.state().chosen_presets, vec!["Tutoriel", "Supprimé"]);
}

#[test]
fn each_checkbox_publishes_its_new_state() {
    let (_deps, sink, controller) = setup();
    controller.dispatch(PanelAction::Effects);
    assert!(last_sent(&sink).snapshot.effects_active);
    controller.dispatch(PanelAction::Typing);
    assert!(last_sent(&sink).snapshot.typing_enabled);
    controller.dispatch(PanelAction::Typing);
    assert!(!last_sent(&sink).snapshot.typing_enabled);
    controller.dispatch(PanelAction::SystemSound);
    assert!(last_sent(&sink).snapshot.system_sound_enabled);
    controller.dispatch(PanelAction::Captions);
    assert!(last_sent(&sink).snapshot.captions_enabled);
    controller.dispatch(PanelAction::CameraBubble);
    assert!(last_sent(&sink).snapshot.camera_enabled);
}

/// Chaque interrupteur d'effet publie son état, sans toucher au général ni aux autres.
#[test]
fn each_effect_switch_publishes_and_leaves_the_others_alone() {
    let (deps, sink, controller) = setup();
    deps.state().effects = true;
    controller.dispatch(PanelAction::ClickEffects);
    let sent = last_sent(&sink).snapshot;
    assert!(sent.click_effects_enabled);
    assert!(!sent.ring_enabled && !sent.key_display_enabled);
    assert!(sent.effects_active);
    controller.dispatch(PanelAction::Ring);
    controller.dispatch(PanelAction::KeyDisplay);
    controller.dispatch(PanelAction::ClickEffects);
    let sent = last_sent(&sink).snapshot;
    assert!(sent.ring_enabled && sent.key_display_enabled && !sent.click_effects_enabled);
    assert_eq!(sent_count(&sink), 4);
}

/// « Projecteur » du panneau change l'interrupteur et le publie ; le reste ne bouge pas.
#[test]
fn spotlight_switch_publishes_and_leaves_the_others_alone() {
    let (deps, sink, controller) = setup();
    deps.state().effects = true;
    controller.dispatch(PanelAction::Spotlight);
    let sent = last_sent(&sink).snapshot;
    assert!(sent.spotlight_enabled);
    assert!(!sent.ring_enabled && !sent.click_effects_enabled && !sent.key_display_enabled);
    assert!(sent.effects_active);
}

#[test]
fn busy_camera_ignores_the_click_and_publishes_nothing() {
    let (deps, sink, controller) = setup();
    deps.state().camera_busy = true;
    controller.dispatch(PanelAction::CameraBubble);
    assert_eq!(sent_count(&sink), 0);
    assert!(!deps.state().camera_enabled);
}

/// Ctrl + Maj + R : le chemin commun met à jour le menu, puis publie, et surveille l'arrêt automatique.
#[test]
fn shortcut_start_refreshes_the_menu_then_publishes() {
    let (deps, sink, controller) = setup();
    controller.recording(RecordingOp::Toggle);
    assert!(last_sent(&sink).snapshot.is_recording);
    assert_eq!(deps.state().tray_refreshes, 1);
    assert_eq!(deps.state().watches, 1);
}

/// « Réglages » du panneau ouvre la fenêtre, sans rien publier ni toucher aux interrupteurs.
#[test]
fn settings_action_opens_the_settings_window_only() {
    let (deps, sink, controller) = setup();
    controller.dispatch(PanelAction::Settings);
    assert_eq!(deps.state().settings_opens, 1);
    assert_eq!(sent_count(&sink), 0);
}

/// Un enregistrement qui démarre ferme les Réglages, par le chemin commun ; un arrêt ou un appui ignoré, non.
#[test]
fn recording_start_closes_the_settings_window() {
    let (deps, _sink, controller) = setup();
    controller.recording(RecordingOp::Toggle);
    assert_eq!(deps.state().settings_closes, 1);
    controller.recording(RecordingOp::Toggle);
    assert_eq!(deps.state().settings_closes, 1);
}

/// La barre : pause, puis arrêt, chacun publié.
#[test]
fn bar_pause_then_stop_publish_their_state() {
    let (_deps, sink, controller) = setup();
    controller.recording(RecordingOp::Toggle);
    controller.recording(RecordingOp::Pause);
    assert!(last_sent(&sink).snapshot.is_paused);
    controller.recording(RecordingOp::Stop);
    assert!(!last_sent(&sink).snapshot.is_recording);
}

/// Un appui ignoré (rien à arrêter) ne publie rien et ne touche pas au menu.
#[test]
fn ignored_press_publishes_nothing() {
    let (deps, sink, controller) = setup();
    controller.recording(RecordingOp::Stop);
    assert_eq!(sent_count(&sink), 0);
    assert_eq!(deps.state().tray_refreshes, 0);
}

/// Panneau déjà caché : la case « Enregistrer » n'agit pas (second clic arrivé après la fermeture).
#[test]
fn panel_recording_with_closed_panel_does_nothing() {
    let (deps, sink, controller) = setup();
    deps.state().panel_open = false;
    controller.dispatch(PanelAction::Recording);
    assert_eq!(sent_count(&sink), 0);
    assert!(deps.state().ops.is_empty());
}

/// L'ouverture du panneau envoie l'état lu à cet instant, pas un état plus ancien.
#[test]
fn publish_sends_the_state_read_at_send_time() {
    let (deps, sink, controller) = setup();
    deps.state().recording = true;
    controller.publish();
    assert!(last_sent(&sink).snapshot.is_recording);
}

fn plug_microphones(deps: &FakeDeps) {
    deps.state().plugged_microphones = vec![
        MicrophoneEntry {
            id: "usb-1".to_string(),
            name: "Rode NT-USB".to_string(),
        },
        MicrophoneEntry {
            id: "cam-1".to_string(),
            name: "Micro de la webcam".to_string(),
        },
    ];
}

/// Le panneau qui s'ouvre relit la liste, la republie ; le choix, d'abord le défaut, s'applique et se republie.
#[test]
fn chosen_microphone_is_published_and_kept() {
    let (deps, sink, controller) = setup();
    plug_microphones(&deps);
    controller.start_microphone_watch();
    let sent = last_sent(&sink);
    assert_eq!(sent.microphones.len(), 2);
    assert_eq!(sent.microphone_id, None);

    controller.choose_microphone(Some("usb-1"));
    assert_eq!(last_sent(&sink).microphone_id.as_deref(), Some("usb-1"));
    assert_eq!(deps.state().microphone_saves, 1);

    controller.choose_microphone(None);
    assert_eq!(last_sent(&sink).microphone_id, None);
}

/// Un identifiant hors de la liste est refusé : rien n'est gardé, l'état réel revient au panneau.
#[test]
fn unknown_microphone_is_refused_and_the_real_state_comes_back() {
    let (deps, sink, controller) = setup();
    plug_microphones(&deps);
    controller.start_microphone_watch();
    controller.choose_microphone(Some("cam-1"));
    controller.choose_microphone(Some("micro-debranche"));
    assert_eq!(last_sent(&sink).microphone_id.as_deref(), Some("cam-1"));
    assert_eq!(deps.state().microphone_saves, 1);
}

/// Choisi pendant un enregistrement : le choix est pris pour la vidéo suivante, la vidéo en cours ne bouge pas.
#[test]
fn microphone_chosen_while_recording_leaves_the_recording_alone() {
    let (deps, sink, controller) = setup();
    plug_microphones(&deps);
    controller.start_microphone_watch();
    controller.recording(RecordingOp::Toggle);
    controller.choose_microphone(Some("usb-1"));
    let sent = last_sent(&sink);
    assert!(sent.snapshot.is_recording);
    assert_eq!(sent.microphone_id.as_deref(), Some("usb-1"));
    assert_eq!(deps.state().ops.len(), 1);
}

/// Micro choisi puis débranché, panneau ouvert : la page le voit « absent » (son nom reste affiché) ;
/// rebranché, il redevient le micro de la vidéo suivante sans être rechoisi. Avant la première
/// lecture de la liste, il n'est jamais déclaré absent.
#[test]
fn chosen_microphone_unplugged_is_shown_missing_then_found_again() {
    let (deps, sink, controller) = setup();
    plug_microphones(&deps);
    controller.start_microphone_watch();
    controller.choose_microphone(Some("usb-1"));
    assert!(!last_sent(&sink).microphone_missing);

    let usb = deps.state().plugged_microphones.remove(0);
    controller.start_microphone_watch();
    let sent = last_sent(&sink);
    assert!(sent.microphone_missing);
    assert_eq!(sent.microphone_id.as_deref(), Some("usb-1"));
    assert_eq!(sent.microphone_name.as_deref(), Some("Rode NT-USB"));

    deps.state().plugged_microphones.push(usb);
    controller.start_microphone_watch();
    assert!(!last_sent(&sink).microphone_missing);
}

/// Aucun micro branché : la liste lue est vide (et la page le dit), sans choix déclaré absent.
#[test]
fn no_microphone_is_a_loaded_empty_list() {
    let (_deps, sink, controller) = setup();
    controller.start_microphone_watch();
    let sent = last_sent(&sink);
    assert!(sent.microphones_loaded);
    assert!(sent.microphones.is_empty());
    assert!(!sent.microphone_missing);
}
