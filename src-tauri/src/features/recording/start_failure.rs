// Un démarrage manqué est dit au créateur par une notification Windows, quel que soit le chemin
// (menu, raccourci, panneau, barre) : la règle est dans le service, pas dans l'interface.

use super::RecorderError;
use super::domain::notice::Notice;
use super::domain::start_failure::StartFailure;
use super::recording_service::{RecordingService, ToggleOutcome};
use super::session::SessionError;

/// Classe l'erreur d'un démarrage. `None` : rien à dire de plus (appui ignoré, disque plein déjà
/// annoncé par sa propre notification, ou échec qui ne vient pas d'un démarrage).
pub(super) fn classify(error: &SessionError) -> Option<StartFailure> {
    match error {
        SessionError::Folder(_) => Some(StartFailure::Folder),
        SessionError::Recorder(RecorderError::NoScreen) => Some(StartFailure::Screen),
        SessionError::Recorder(RecorderError::Start) => Some(StartFailure::Capture),
        SessionError::Recorder(_)
        | SessionError::NotReady
        | SessionError::NotRecording
        | SessionError::DiskFull => None,
    }
}

impl RecordingService {
    /// Prévient le créateur que l'enregistrement n'a pas démarré, puis rend l'échec à l'appelant.
    pub(super) fn start_failed(&self, error: SessionError) -> ToggleOutcome {
        if let Some(cause) = classify(&error) {
            eprintln!("démarrage de l'enregistrement impossible : {error:?}");
            self.notifier.notify(Notice::StartFailed(cause));
        }
        ToggleOutcome::Failed(error)
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::features::recording::{
        DiskGuard, DiskLimits, DiskSpace, LocalMoment, Notifier, Recorder, RecordingControls,
        RecordingSession, ScreenTarget, SharedRecording, StartContext,
    };

    /// Enregistreur doublé : son démarrage réussit ou échoue selon `fails`.
    struct Scripted {
        fails: bool,
    }

    impl Recorder for Scripted {
        fn start(&mut self, _file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
            if self.fails {
                Err(RecorderError::Start)
            } else {
                Ok(())
            }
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

    #[derive(Default)]
    struct Heard(Mutex<Vec<Notice>>);

    impl Notifier for Heard {
        fn notify(&self, notice: Notice) {
            self.0.lock().unwrap().push(notice);
        }
    }

    struct Disk(u64);

    impl DiskSpace for Disk {
        fn free_bytes(&self, _folder: &Path) -> Option<u64> {
            Some(self.0)
        }
    }

    fn context(videos_root: PathBuf) -> StartContext {
        StartContext {
            videos_root,
            folder: Default::default(),
            moment: LocalMoment {
                year: 2026,
                month: 12,
                day: 9,
                hour: 9,
                minute: 0,
            },
            screen: ScreenTarget {
                handle: 1,
                left: 0,
                top: 0,
                width: 1920,
                height: 1080,
            },
        }
    }

    fn service_with(session: RecordingSession, heard: &Arc<Heard>) -> RecordingService {
        let shared = SharedRecording::from_session(session);
        RecordingService::new(
            shared,
            Arc::new(Quiet),
            Arc::clone(heard) as Arc<dyn Notifier>,
        )
    }

    fn temp_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("wouzz-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("dossier temporaire");
        root
    }

    #[test]
    fn folder_screen_and_capture_errors_are_classified() {
        let folder = SessionError::Folder(io::Error::from(io::ErrorKind::PermissionDenied));
        assert_eq!(classify(&folder), Some(StartFailure::Folder));
        let screen = SessionError::Recorder(RecorderError::NoScreen);
        assert_eq!(classify(&screen), Some(StartFailure::Screen));
        let capture = SessionError::Recorder(RecorderError::Start);
        assert_eq!(classify(&capture), Some(StartFailure::Capture));
    }

    #[test]
    fn disk_full_and_ignored_presses_have_no_start_failure() {
        assert_eq!(classify(&SessionError::DiskFull), None);
        assert_eq!(classify(&SessionError::NotReady), None);
        assert_eq!(classify(&SessionError::NotRecording), None);
        assert_eq!(
            classify(&SessionError::Recorder(RecorderError::Finish)),
            None
        );
    }

    #[test]
    fn a_capture_that_fails_to_start_notifies_once_with_a_plain_cause() {
        let heard = Arc::new(Heard::default());
        let session = RecordingSession::new(Box::new(Scripted { fails: true }));
        let service = service_with(session, &heard);
        let root = temp_root("start-failed");
        let outcome = service.toggle_with(|| Ok(context(root.clone())));
        assert!(matches!(outcome, ToggleOutcome::Failed(_)));
        let notices = heard.0.lock().unwrap();
        assert_eq!(*notices, vec![Notice::StartFailed(StartFailure::Capture)]);
        let text = format!("{} {}", notices[0].title(), notices[0].body());
        assert!(!text.contains("0x") && !text.contains(":\\"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_screen_or_folder_notifies_at_the_context_step() {
        let heard = Arc::new(Heard::default());
        let session = RecordingSession::new(Box::new(Scripted { fails: false }));
        let service = service_with(session, &heard);
        service.toggle_with(|| Err(SessionError::Recorder(RecorderError::NoScreen)));
        service.toggle_with(|| {
            Err(SessionError::Folder(io::Error::from(
                io::ErrorKind::NotFound,
            )))
        });
        assert_eq!(
            *heard.0.lock().unwrap(),
            vec![
                Notice::StartFailed(StartFailure::Screen),
                Notice::StartFailed(StartFailure::Folder),
            ]
        );
    }

    #[test]
    fn a_full_disk_keeps_its_own_notification_without_a_second_one() {
        let heard = Arc::new(Heard::default());
        let guard = DiskGuard::new(
            Arc::new(Disk(0)),
            Arc::clone(&heard) as Arc<dyn Notifier>,
            DiskLimits::default(),
        );
        let session =
            RecordingSession::new(Box::new(Scripted { fails: false })).with_disk_guard(guard);
        let service = service_with(session, &heard);
        let root = temp_root("start-disk-full");
        let outcome = service.toggle_with(|| Ok(context(root.clone())));
        assert!(matches!(
            outcome,
            ToggleOutcome::Failed(SessionError::DiskFull)
        ));
        assert_eq!(*heard.0.lock().unwrap(), vec![Notice::DiskFullAtStart]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
