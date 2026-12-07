// La pause et la reprise d'un enregistrement, depuis la barre. Même garde que « Arrêter » : un appui
// de trop (double clic, démarrage ou arrêt en cours) est ignoré.

use std::sync::atomic::{AtomicBool, Ordering};

use super::ScreenTarget;
use super::recording_service::{RecordingService, ToggleOutcome};
use super::session::RecordingSession;

impl RecordingService {
    /// Met l'enregistrement en pause s'il est en cours. Un second appui (double clic) pendant la
    /// pause, ou pendant un démarrage ou un arrêt, est ignoré : une seule pause.
    pub fn pause(&self) -> ToggleOutcome {
        let Some(mut session) = self.shared.try_lock_briefly() else {
            return ToggleOutcome::Busy;
        };
        match session.pause() {
            Ok(()) => self.announce_pause(&session, true, ToggleOutcome::Paused),
            Err(_) => ToggleOutcome::Busy,
        }
    }

    /// Reprend l'enregistrement s'il est en pause ; sinon l'appui est ignoré.
    pub fn resume(&self) -> ToggleOutcome {
        let Some(mut session) = self.shared.try_lock_briefly() else {
            return ToggleOutcome::Busy;
        };
        match session.resume() {
            Ok(()) => self.announce_pause(&session, false, ToggleOutcome::Resumed),
            Err(_) => ToggleOutcome::Busy,
        }
    }

    /// L'enregistrement est-il en pause ? Reste vrai pendant le compte à rebours de reprise.
    pub fn is_paused(&self) -> bool {
        self.shared.is_paused()
    }

    /// L'entrée « Mettre en pause » / « Reprendre » du menu : met en pause, ou reprend après le compte
    /// à rebours. Sans enregistrement en cours, l'appui est ignoré.
    pub fn toggle_pause(&self) -> ToggleOutcome {
        if self.is_paused() {
            self.resume_after_countdown()
        } else {
            self.pause()
        }
    }

    /// « Reprendre » du créateur : « 3, 2, 1 » à l'écran, puis la reprise. La prise reste en pause
    /// pendant le compte à rebours (rien n'en entre dans la vidéo) et le verrou est rendu : « Arrêter »
    /// ou Ctrl + Maj + R arrêtent alors la vidéo, jusqu'à la pause. Un second appui pendant le compte
    /// à rebours est ignoré.
    pub fn resume_after_countdown(&self) -> ToggleOutcome {
        let Some(screen) = self.paused_screen() else {
            return ToggleOutcome::Busy;
        };
        if self.is_resuming.swap(true, Ordering::AcqRel) {
            return ToggleOutcome::Busy;
        }
        // Le drapeau retombe à la sortie, même si le compte à rebours plante.
        let _resuming = ResumingGuard(&self.is_resuming);
        self.controls.run_resume_countdown(screen);
        // Arrêtée pendant le compte à rebours, la prise n'est plus en pause : `resume` ignore l'appel.
        self.resume()
    }

    /// L'écran de la prise si elle est en pause (sans attendre : un arrêt en cours rend `None`).
    fn paused_screen(&self) -> Option<ScreenTarget> {
        let session = self.shared.try_lock_briefly()?;
        session.state().is_paused().then(|| session.screen())?
    }

    /// La prise est-elle encore en pause ? Attend au plus 20 ms ; un démarrage ou un arrêt en cours
    /// répond « non », ce qui retire le compte à rebours de reprise.
    pub fn is_still_paused(&self) -> bool {
        self.shared
            .try_lock_briefly()
            .is_some_and(|session| session.state().is_paused())
    }

    /// Dit à la barre où en est le chrono : figé à la durée enregistrée, ou reparti de là.
    fn announce_pause(
        &self,
        session: &RecordingSession,
        is_paused: bool,
        outcome: ToggleOutcome,
    ) -> ToggleOutcome {
        let recorded = session.recorded().unwrap_or_default();
        self.controls.set_pause(is_paused, recorded);
        outcome
    }
}

/// Remet `is_resuming` à faux à la sortie du compte à rebours, même si le fil plante : sinon la
/// reprise resterait bloquée jusqu'au redémarrage de Wouzz.
struct ResumingGuard<'a>(&'a AtomicBool);

impl Drop for ResumingGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process;
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use crate::features::recording::{
        LocalMoment, Notice, Notifier, Recorder, RecorderError, RecordingControls,
        RecordingService, ScreenTarget, SharedRecording, StartContext, ToggleOutcome,
    };

    /// Enregistreur muet : seul le verrou de la session est en jeu.
    struct Silent;

    impl Recorder for Silent {
        fn start(&mut self, _file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
            Ok(())
        }

        fn stop(&mut self) -> Result<(), RecorderError> {
            Ok(())
        }
    }

    struct Quiet;

    impl RecordingControls for Quiet {
        fn run_countdown(&self, _screen: ScreenTarget) {}
        fn show_bar(&self) {}
        fn close_windows(&self) {}
    }

    struct SilentNotifier;

    impl Notifier for SilentNotifier {
        fn notify(&self, _notice: Notice) {}
    }

    /// Un coup d'œil d'une surveillance (elle tient la session 5 ms) ne fait plus ignorer « Reprendre ».
    #[test]
    fn resume_during_a_short_glance_by_a_watch_is_not_ignored() {
        let videos = std::env::temp_dir().join(format!("wouzz-pause-glance-{}", process::id()));
        let _ = fs::remove_dir_all(&videos);
        fs::create_dir_all(&videos).expect("dossier temporaire");
        let shared = SharedRecording::with_recorder(Box::new(Silent));
        let service = RecordingService::new(shared, Arc::new(Quiet), Arc::new(SilentNotifier));
        let context = StartContext {
            videos_root: videos.clone(),
            folder: Default::default(),
            moment: LocalMoment {
                year: 2026,
                month: 12,
                day: 7,
                hour: 9,
                minute: 6,
            },
            screen: ScreenTarget {
                handle: 1,
                left: 0,
                top: 0,
                width: 1920,
                height: 1080,
            },
        };
        assert!(matches!(
            service.toggle_with(|| Ok(context)),
            ToggleOutcome::Started
        ));
        assert!(matches!(service.pause(), ToggleOutcome::Paused));

        let holder = service.shared.clone();
        let (held, is_held) = mpsc::channel();
        let glance = thread::spawn(move || {
            let _session = holder.lock_waiting();
            let _ = held.send(());
            thread::sleep(Duration::from_millis(5));
        });
        is_held.recv().expect("le coup d'œil tient la session");
        assert!(matches!(service.resume(), ToggleOutcome::Resumed));
        glance.join().expect("coup d'œil terminé");
        let _ = fs::remove_dir_all(&videos);
    }
}
