// Horloge commune de l'image et de la voix : toutes deux sont placées sur la même ligne de temps,
// celle du compteur de performance de Windows (QPC, en pas de 100 ns). L'origine est l'instant de
// capture de la première image : c'est aussi le « zéro » de l'encodeur vidéo.
//
// L'encodeur date les paquets de son en comptant les échantillons reçus. Cette cadence suit
// l'horloge de la carte son, qui dérive de plusieurs dixièmes de seconde en 30 minutes par rapport
// à l'image. On ne s'y fie donc jamais seul : chaque paquet garde l'horodatage QPC de sa capture,
// et l'écart entre sa position réelle et le nombre d'échantillons déjà écrits est rattrapé en
// insérant du silence (trou) ou en écartant des échantillons (carte son plus rapide).
//
// Une pause retire de la ligne de temps l'intervalle qu'elle couvre : une image ou un paquet daté dans
// la pause est écarté, un autre daté après elle est ramené de la durée de la pause. Image et son
// partagent cette même règle, donc ce qui suit la reprise tombe juste après ce qui précède la pause.

use std::time::Duration;

/// Pas du compteur de performance utilisé par Windows pour dater images et sons (100 ns).
pub const TICKS_PER_SECOND: i64 = 10_000_000;
/// Échantillons par seconde de la voix enregistrée.
pub const VOICE_SAMPLE_RATE: u32 = 48_000;
/// Canaux de la voix : stéréo. Les échantillons circulent entrelacés (gauche, droite, gauche…) ;
/// l'horloge, elle, compte en trames (une trame = un échantillon par canal).
pub const VOICE_CHANNELS: usize = 2;
/// Écart toléré entre la position réelle d'un paquet et le compte d'échantillons : 20 ms, soit
/// la limite imperceptible fixée par la spec. Au-delà, on recale.
const MAX_DRIFT_TICKS: i64 = TICKS_PER_SECOND / 50;

/// Une durée en pas de 100 ns.
pub fn duration_ticks(duration: Duration) -> i64 {
    (duration.as_nanos() / 100) as i64
}

/// Ce qu'il faut faire d'un paquet de son pour qu'il tombe à sa vraie place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Alignment {
    /// Échantillons de silence à écrire avant le paquet (trou dans les paquets reçus).
    pub silence_frames: u64,
    /// Échantillons du début du paquet à écarter (avant l'origine, ou carte son en avance).
    pub skip_frames: usize,
}

impl Alignment {
    /// Le paquet entier est écarté (daté avant l'origine ou dans une pause).
    pub fn dropped(frames: usize) -> Self {
        Self {
            silence_frames: 0,
            skip_frames: frames,
        }
    }
}

pub struct AvClock {
    sample_rate: u32,
    /// Instant de la première image sur la ligne de temps sans pauses ; inconnu avant elle.
    origin: Option<i64>,
    /// Échantillons déjà donnés à l'encodeur (silence compris) : sa propre horloge de son.
    frames_written: u64,
    /// Les pauses terminées, en instants QPC bruts (début inclus, fin exclue), dans l'ordre.
    pauses: Vec<(i64, i64)>,
    /// Début (QPC brut) de la pause en cours.
    open_pause: Option<i64>,
}

impl AvClock {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            origin: None,
            frames_written: 0,
            pauses: Vec::new(),
            open_pause: None,
        }
    }

    /// Début d'une pause à cet instant QPC ; sans effet si une pause est déjà en cours.
    pub fn pause(&mut self, qpc: i64) {
        self.open_pause.get_or_insert(qpc);
    }

    /// Fin de la pause en cours à cet instant QPC ; sans effet hors pause.
    pub fn resume(&mut self, qpc: i64) {
        if let Some(start) = self.open_pause.take() {
            self.pauses.push((start, qpc.max(start)));
        }
    }

    pub fn is_paused(&self) -> bool {
        self.open_pause.is_some()
    }

    /// Y a-t-il eu une pause (en cours ou terminée) ? Sans pause, la date d'une image est celle de sa capture.
    pub fn has_paused(&self) -> bool {
        self.open_pause.is_some() || !self.pauses.is_empty()
    }

    /// Instant QPC brut ramené sur la ligne de temps sans pauses ; `None` s'il tombe dans une pause.
    pub fn timeline_qpc(&self, qpc: i64) -> Option<i64> {
        let mut removed = 0;
        for &(start, end) in &self.pauses {
            if qpc >= end {
                removed += end - start;
            } else if qpc >= start {
                return None;
            }
        }
        if self.open_pause.is_some_and(|start| qpc >= start) {
            return None;
        }
        Some(qpc - removed)
    }

    /// Place une image capturée à cet instant QPC : sa date sur la ligne de temps sans pauses, qui
    /// est aussi la date à donner à l'encodeur. `None` dans une pause. La première image fixe l'origine.
    pub fn place_frame(&mut self, frame_qpc: i64) -> Option<i64> {
        let timeline = self.timeline_qpc(frame_qpc)?;
        self.set_origin(timeline);
        Some(timeline)
    }

    /// Fixe l'origine commune à l'instant de capture de la première image ; les appels suivants
    /// sont sans effet : l'origine ne bouge plus.
    pub fn set_origin(&mut self, frame_qpc: i64) {
        self.origin.get_or_insert(frame_qpc);
    }

    /// Instant QPC de la première image ; `None` tant qu'aucune image n'est arrivée.
    pub fn origin(&self) -> Option<i64> {
        self.origin
    }

    /// Position de cette image dans la vidéo (100 ns depuis l'origine, pauses retirées) ; `None` avant
    /// l'origine ou dans une pause.
    pub fn video_position(&self, frame_qpc: i64) -> Option<i64> {
        let timeline = self.timeline_qpc(frame_qpc)?;
        self.origin.map(|origin| timeline - origin)
    }

    /// Position (100 ns depuis l'origine) du prochain échantillon que l'encodeur datera.
    pub fn audio_position(&self) -> i64 {
        self.frames_to_ticks(self.frames_written)
    }

    /// Date (sur la ligne de temps sans pauses) où en est le son déjà écrit : l'origine plus la position
    /// du son. `None` tant qu'il n'y a pas d'origine. Un paquet daté ici tombe juste après le son écrit.
    pub fn current_qpc(&self) -> Option<i64> {
        self.origin.map(|origin| origin + self.audio_position())
    }

    /// Place un paquet de `frames` échantillons capturé à l'instant QPC brut `packet_qpc` : écarté
    /// s'il tombe dans une pause, sinon placé sur la ligne de temps sans pauses.
    pub fn align_packet(&mut self, packet_qpc: i64, frames: usize) -> Alignment {
        match self.timeline_qpc(packet_qpc) {
            Some(timeline) => self.align_on_timeline(timeline, frames),
            None => Alignment::dropped(frames),
        }
    }

    /// Place un paquet daté sur la ligne de temps sans pauses, et compte ce qui sera écrit (silence
    /// puis paquet amputé). Sans origine, le paquet est entièrement écarté : il est antérieur à la
    /// première image.
    pub fn align_on_timeline(&mut self, packet_qpc: i64, frames: usize) -> Alignment {
        let Some(origin) = self.origin else {
            return Alignment::dropped(frames);
        };
        let gap = (packet_qpc - origin) - self.audio_position();
        // Le tout premier paquet se cale exactement : la tolérance ne sert qu'à la suite.
        let tolerance = if self.frames_written == 0 {
            0
        } else {
            MAX_DRIFT_TICKS
        };
        let mut alignment = Alignment::default();
        if gap > tolerance {
            alignment.silence_frames = self.ticks_to_frames(gap);
        } else if gap < -tolerance {
            alignment.skip_frames = self.ticks_to_frames(-gap).min(frames as u64) as usize;
        }
        let kept = (frames - alignment.skip_frames) as u64;
        self.frames_written += alignment.silence_frames + kept;
        alignment
    }

    /// Comble de silence l'espace entre la fin du son déjà écrit et `position` (100 ns depuis
    /// l'origine), et compte ce silence : sert quand le micro a disparu. Rend le nombre
    /// d'échantillons à écrire, 0 si le son est déjà au-delà.
    pub fn fill_silence_to(&mut self, position: i64) -> u64 {
        let gap = position - self.audio_position();
        if gap <= 0 {
            return 0;
        }
        let frames = self.ticks_to_frames(gap);
        self.frames_written += frames;
        frames
    }

    fn frames_to_ticks(&self, frames: u64) -> i64 {
        (frames as i128 * TICKS_PER_SECOND as i128 / self.sample_rate as i128) as i64
    }

    fn ticks_to_frames(&self, ticks: i64) -> u64 {
        (ticks as i128 * self.sample_rate as i128 / TICKS_PER_SECOND as i128) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKET: usize = 480; // 10 ms à 48 kHz
    const TEN_MS: i64 = TICKS_PER_SECOND / 100;

    fn clock_at(origin: i64) -> AvClock {
        let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
        clock.set_origin(origin);
        clock
    }

    #[test]
    fn packet_before_any_image_is_dropped() {
        let mut clock = AvClock::new(VOICE_SAMPLE_RATE);
        let alignment = clock.align_packet(5, PACKET);
        assert_eq!(alignment.skip_frames, PACKET);
        assert_eq!(clock.audio_position(), 0);
    }

    #[test]
    fn current_position_follows_the_sound_written() {
        let mut clock = clock_at(1_000);
        assert_eq!(clock.current_qpc(), Some(1_000));
        clock.align_packet(1_000, PACKET);
        assert_eq!(clock.current_qpc(), Some(1_000 + TEN_MS));
        assert_eq!(AvClock::new(VOICE_SAMPLE_RATE).current_qpc(), None);
    }

    #[test]
    fn origin_never_moves() {
        let mut clock = clock_at(1_000);
        clock.set_origin(9_999);
        assert_eq!(clock.video_position(1_500), Some(500));
    }

    #[test]
    fn first_packet_starting_late_is_preceded_by_silence() {
        let mut clock = clock_at(0);
        let alignment = clock.align_packet(TEN_MS, PACKET);
        assert_eq!(alignment.silence_frames, PACKET as u64);
        assert_eq!(clock.audio_position(), 2 * TEN_MS);
    }

    #[test]
    fn first_packet_starting_early_loses_its_head() {
        let mut clock = clock_at(TEN_MS);
        let alignment = clock.align_packet(0, PACKET);
        assert_eq!(alignment.skip_frames, PACKET);
    }

    #[test]
    fn small_jitter_is_left_alone() {
        let mut clock = clock_at(0);
        clock.align_packet(0, PACKET);
        let alignment = clock.align_packet(TEN_MS + 50_000, PACKET); // 5 ms de retard
        assert_eq!(alignment, Alignment::default());
    }

    #[test]
    fn sound_card_running_ahead_is_trimmed() {
        let mut clock = clock_at(0);
        clock.align_packet(0, PACKET);
        // Le paquet suivant (100 ms) date de 25 ms de moins que le compte : 25 ms sont écartés.
        let alignment = clock.align_packet(TEN_MS - 250_000, 4_800);
        assert_eq!(alignment.skip_frames, 1_200);
        // 10 ms déjà écrites + 75 ms gardées.
        assert_eq!(clock.audio_position(), TEN_MS + 750_000);
    }

    #[test]
    fn hole_in_packets_is_filled_with_silence() {
        let mut clock = clock_at(0);
        clock.align_packet(0, PACKET);
        // 200 ms sans paquet, puis un paquet daté à 210 ms : 200 ms de silence.
        let alignment = clock.align_packet(21 * TEN_MS, PACKET);
        assert_eq!(alignment.silence_frames, 9_600);
        assert_eq!(clock.audio_position(), 22 * TEN_MS);
    }

    #[test]
    fn silence_fills_the_space_up_to_the_wanted_position() {
        let mut clock = clock_at(0);
        clock.align_packet(0, PACKET);
        // Le son s'arrête à 10 ms ; le micro a disparu, on veut du son jusqu'à 50 ms.
        assert_eq!(clock.fill_silence_to(5 * TEN_MS), 4 * PACKET as u64);
        assert_eq!(clock.audio_position(), 5 * TEN_MS);
        assert_eq!(clock.fill_silence_to(TEN_MS), 0);
    }
}
