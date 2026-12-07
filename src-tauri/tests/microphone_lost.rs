// Cas limite du plan (sans scénario dans la spec) : le micro disparaît en cours d'enregistrement
// (casque USB débranché). L'image continue, la piste son reçoit du silence jusqu'à l'arrêt, la
// vidéo est finalisée, l'état passe à « sans voix » et une notification le dit. Le micro, l'encodeur
// et le notificateur sont des doublures ; la voix passe par le vrai `VoiceFeed`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use wouzz_lib::features::recording::domain::av_clock::{
    AvClock, TICKS_PER_SECOND, VOICE_CHANNELS, VOICE_SAMPLE_RATE,
};
use wouzz_lib::features::recording::{
    AudioPacket, AudioSink, LocalMoment, Microphone, MicrophoneError, MicrophoneRead, Notice,
    Notifier, Recorder, RecorderError, RecordingControls, RecordingService, RecordingSession,
    ScreenTarget, SessionError, SharedClock, SharedRecording, StartContext, ToggleOutcome,
    VoiceFeed, VoiceLoss,
};

const WAIT: Duration = Duration::from_secs(10);
/// Durée de silence attendue avant l'arrêt : le test laisse passer 300 ms après la disparition.
const WAITED_AFTER_LOSS: Duration = Duration::from_millis(300);
const FIRST_FRAME_QPC: i64 = 7_300_000_000_000;
const PACKET_FRAMES: usize = 480;
const PACKETS_BEFORE_LOSS: u64 = 100;
const VOICE: i16 = 1;

const SCREEN: ScreenTarget = ScreenTarget {
    handle: 1,
    left: 0,
    top: 0,
    width: 1920,
    height: 1080,
};

const DEC_6_14_32: LocalMoment = LocalMoment {
    year: 2026,
    month: 12,
    day: 6,
    hour: 14,
    minute: 32,
};

/// Un micro qui donne 1 s de voix (paquets de 10 ms bien datés), puis disparaît.
struct UnpluggedMicrophone {
    next_packet: u64,
}

impl Microphone for UnpluggedMicrophone {
    fn read(&mut self) -> Result<MicrophoneRead, MicrophoneError> {
        if self.next_packet == PACKETS_BEFORE_LOSS {
            return Err(MicrophoneError::Read);
        }
        let qpc_start = FIRST_FRAME_QPC + self.next_packet as i64 * TICKS_PER_SECOND / 100;
        self.next_packet += 1;
        Ok(MicrophoneRead::Packet(AudioPacket {
            qpc_start,
            samples: vec![VOICE; PACKET_FRAMES * VOICE_CHANNELS],
        }))
    }
}

/// Ce que la piste son de l'encodeur a reçu : de la voix, puis du silence (des zéros).
#[derive(Default)]
struct Track {
    voice_frames: u64,
    silence_frames: u64,
}

struct TrackSink(Arc<Mutex<Track>>);

impl AudioSink for TrackSink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        let mut track = self.0.lock().expect("piste");
        for frame in samples.as_chunks::<VOICE_CHANNELS>().0.iter() {
            if frame[0] == 0 {
                track.silence_frames += 1;
            } else {
                track.voice_frames += 1;
            }
        }
        Ok(())
    }
}

/// Enregistreur doublé : la voix passe par le vrai `VoiceFeed`, le micro disparaît aussitôt après
/// 1 s de voix ; l'arrêt clôt le fichier (l'image, elle, n'est jamais interrompue).
struct VoiceRecorder {
    file: Option<PathBuf>,
    stop: Arc<AtomicBool>,
    loss: VoiceLoss,
    track: Arc<Mutex<Track>>,
    voice: Option<JoinHandle<()>>,
}

impl Recorder for VoiceRecorder {
    fn start(&mut self, file: PathBuf, _screen: ScreenTarget) -> Result<(), RecorderError> {
        let clock: SharedClock = Arc::new(Mutex::new(AvClock::new(VOICE_SAMPLE_RATE)));
        clock.lock().expect("horloge").set_origin(FIRST_FRAME_QPC);
        let sink = TrackSink(Arc::clone(&self.track));
        let mut feed = VoiceFeed::new(clock, Box::new(sink)).with_loss(self.loss.clone());
        let stop = Arc::clone(&self.stop);
        self.voice = Some(thread::spawn(move || {
            let mut microphone = UnpluggedMicrophone { next_packet: 0 };
            feed.run(&mut microphone, &stop).expect("la voix tourne");
        }));
        self.file = Some(file);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RecorderError> {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(voice) = self.voice.take() {
            voice.join().map_err(|_| RecorderError::Finish)?;
        }
        let file = self.file.take().ok_or(RecorderError::NotRunning)?;
        fs::write(file, b"video finalisee").map_err(|_| RecorderError::Finish)
    }

    fn has_voice(&self) -> bool {
        !self.loss.is_lost()
    }
}

struct ChannelNotifier(Mutex<Sender<Notice>>);

impl Notifier for ChannelNotifier {
    fn notify(&self, notice: Notice) {
        let _ = self.0.lock().expect("canal").send(notice);
    }
}

/// Fenêtres doublées : retient ce que la barre a su de la voix (vrai au départ, faux ensuite).
#[derive(Default)]
struct BarSpy {
    voice_states: Mutex<Vec<bool>>,
}

impl RecordingControls for BarSpy {
    fn run_countdown(&self, _screen: ScreenTarget) {}
    fn show_bar(&self) {}
    fn close_windows(&self) {}
    fn set_voice(&self, has_voice: bool) {
        self.voice_states.lock().expect("états").push(has_voice);
    }
}

struct Setup {
    service: RecordingService,
    bar: Arc<BarSpy>,
    track: Arc<Mutex<Track>>,
    notices: Receiver<Notice>,
    videos: PathBuf,
}

fn setup() -> Setup {
    let videos = std::env::temp_dir().join(format!("wouzz-mic-lost-{}", process::id()));
    let _ = fs::remove_dir_all(&videos);
    fs::create_dir_all(&videos).expect("dossier temporaire");
    let track = Arc::new(Mutex::new(Track::default()));
    let recorder = VoiceRecorder {
        file: None,
        stop: Arc::new(AtomicBool::new(false)),
        loss: VoiceLoss::default(),
        track: Arc::clone(&track),
        voice: None,
    };
    let shared = SharedRecording::from_session(RecordingSession::new(Box::new(recorder)));
    let (sender, notices) = mpsc::channel();
    let bar = Arc::new(BarSpy::default());
    let service = RecordingService::new(
        shared,
        Arc::clone(&bar) as Arc<dyn RecordingControls>,
        Arc::new(ChannelNotifier(Mutex::new(sender))),
    )
    .with_capture_check_interval(Duration::from_millis(1));
    Setup {
        service,
        bar,
        track,
        notices,
        videos,
    }
}

fn context(videos: &Path) -> Result<StartContext, SessionError> {
    Ok(StartContext {
        videos_root: videos.to_path_buf(),
        folder: Default::default(),
        moment: DEC_6_14_32,
        screen: SCREEN,
    })
}

#[test]
fn unplugged_microphone_keeps_the_video_with_silence_and_warns() {
    let setup = setup();
    let started = setup.service.toggle_with(|| context(&setup.videos));
    assert!(matches!(started, ToggleOutcome::Started));
    setup.service.watch(Arc::new(|| true));

    let notice = setup.notices.recv_timeout(WAIT).expect("notification");
    assert_eq!(notice, Notice::MicrophoneLost);
    thread::sleep(WAITED_AFTER_LOSS);
    let stopped = setup.service.stop();

    assert!(matches!(stopped, ToggleOutcome::Stopped));
    let video = setup.videos.join("Wouzz").join("2026-12-06 14-32.mp4");
    assert_eq!(fs::read(video).expect("vidéo gardée"), b"video finalisee");
    // La barre a su « avec voix » au départ, puis « sans voix » à la disparition du micro.
    assert_eq!(*setup.bar.voice_states.lock().unwrap(), [true, false]);
    // 1 s de voix, puis du silence au rythme de l'horloge jusqu'à l'arrêt (≈ 300 ms, pas plus de 3 s).
    let track = setup.track.lock().unwrap();
    assert_eq!(
        track.voice_frames,
        PACKETS_BEFORE_LOSS * PACKET_FRAMES as u64
    );
    let silence = Duration::from_secs_f64(track.silence_frames as f64 / VOICE_SAMPLE_RATE as f64);
    assert!(
        silence >= Duration::from_millis(250),
        "silence de {silence:?}"
    );
    assert!(silence <= Duration::from_secs(3), "silence de {silence:?}");
    let _ = fs::remove_dir_all(&setup.videos);
}
