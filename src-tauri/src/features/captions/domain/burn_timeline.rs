// Le temps de chaque image de la version sous-titrée : la réplique et la bulle se choisissent sur le
// même zéro que l'image écrite. L'encodeur de `windows-capture` date la vidéo à partir de sa première
// image (il retranche l'horodatage de cette image), donc le zéro est celui de la première image lue.
// Domaine pur : des nombres en entrée, un nombre ou une réplique en sortie.

use super::caption_cues::Cue;
use super::srt_reader::cue_index_at;
use crate::features::recording::domain::av_clock::TICKS_PER_SECOND;

const TICKS_PER_MILLISECOND: i64 = TICKS_PER_SECOND / 1_000;

/// Les millisecondes écoulées depuis `origin` (horodatage de la première image, en centaines de
/// nanosecondes) jusqu'à `timestamp`.
pub fn milliseconds_since(origin: i64, timestamp: i64) -> i64 {
    (timestamp - origin) / TICKS_PER_MILLISECOND
}

/// La réplique active sur l'image `timestamp`, comptée depuis `origin` : son rang dans `cues`.
pub fn cue_index_for_frame(cues: &[Cue], origin: i64, timestamp: i64) -> Option<usize> {
    cue_index_at(cues, milliseconds_since(origin, timestamp))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un ticket de 1 ms, en centaines de nanosecondes.
    const MS: i64 = TICKS_PER_MILLISECOND;

    fn cue(start_ms: i64, end_ms: i64) -> Cue {
        Cue {
            start_ms,
            end_ms,
            lines: vec!["Bonjour".to_string()],
        }
    }

    #[test]
    fn first_frame_is_at_zero_whatever_its_timestamp() {
        let origin = 25_000_000;

        assert_eq!(milliseconds_since(origin, origin), 0);
    }

    #[test]
    fn time_is_counted_from_the_first_frame_not_from_zero() {
        // Une source dont la première image est à 2,5 s : la réplique de 2,0 s est à 2,0 s de la vidéo.
        let origin = 2_500 * MS;
        let cues = [cue(2_000, 2_500)];

        assert_eq!(
            cue_index_for_frame(&cues, origin, origin + 1_966 * MS),
            None
        );
        assert_eq!(
            cue_index_for_frame(&cues, origin, origin + 2_000 * MS),
            Some(0)
        );
        assert_eq!(
            cue_index_for_frame(&cues, origin, origin + 2_466 * MS),
            Some(0)
        );
        assert_eq!(
            cue_index_for_frame(&cues, origin, origin + 2_500 * MS),
            None
        );
    }

    #[test]
    fn cues_follow_each_frame_timestamp_with_a_variable_cadence() {
        // Images à 0, 40, 500, 2 000 et 3 000 ms : le rang de la trame ne compte pas, seul l'instant compte.
        let origin = 0;
        let cues = [cue(300, 700), cue(2_000, 2_500)];
        let frames_ms = [0, 40, 500, 2_000, 3_000];
        let chosen: Vec<Option<usize>> = frames_ms
            .iter()
            .map(|ms| cue_index_for_frame(&cues, origin, ms * MS))
            .collect();

        assert_eq!(chosen, vec![None, None, Some(0), Some(1), None]);
    }
}
