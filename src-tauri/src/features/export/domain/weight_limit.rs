// La limite de poids d'un export et le débit d'image qui la respecte : calculé d'après la durée, refusé
// sous un plancher, abaissé si le fichier obtenu dépasse. Règle pure : rien n'est lu ni lancé ici.

use super::export_profile::{FrameLimit, HD_720};

/// 1 Mo = 1 000 000 octets : la plus stricte des deux lectures du « Mo ».
const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const BITS_PER_BYTE: f64 = 8.0;
const MICROSECONDS_PER_SECOND: f64 = 1_000_000.0;
/// La part de la limite visée : deux passes approchent un débit sans le garantir.
const TARGET_SHARE: f64 = 0.95;
/// Ce que le fichier MP4 ajoute aux images et au son (index des paquets).
const CONTAINER_BPS: f64 = 10_000.0;
/// Sous ces débits d'image, un écran enregistré devient illisible.
const HD_720_FLOOR_BPS: u64 = 150_000;
const FLOOR_BPS: u64 = 250_000;

/// Ce qu'on a mesuré dans la vidéo à exporter, paquet par paquet.
#[derive(Clone, Copy, Debug)]
pub struct SourceMeasure {
    pub duration_us: i64,
    pub video_bytes: u64,
    pub audio_bytes: u64,
}

/// Pourquoi rien ne doit être encodé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitRefusal {
    UnknownDuration,
    TooLow,
}

/// Un nombre entier de Mo, 1 au moins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightLimit {
    megabytes: u32,
}

impl WeightLimit {
    pub fn new(megabytes: u32) -> Option<Self> {
        (megabytes >= 1).then_some(Self { megabytes })
    }

    pub fn megabytes(self) -> u32 {
        self.megabytes
    }

    pub fn max_bytes(self) -> u64 {
        u64::from(self.megabytes) * BYTES_PER_MEGABYTE
    }

    /// Le débit d'image à viser. `sound_bps` : `None` quand le son de la source est recopié.
    /// `frame_limit` : la définition du profil, qui fixe le plancher.
    pub fn plan(
        self,
        source: SourceMeasure,
        sound_bps: Option<u64>,
        frame_limit: Option<FrameLimit>,
    ) -> Result<BitratePlan, LimitRefusal> {
        if source.duration_us <= 0 {
            return Err(LimitRefusal::UnknownDuration);
        }
        let seconds = source.duration_us as f64 / MICROSECONDS_PER_SECOND;
        let rate = |bytes: u64| bytes as f64 * BITS_PER_BYTE / seconds;
        let sound = sound_bps.map_or_else(|| rate(source.audio_bytes), |bps| bps as f64);
        let budget = rate(self.max_bytes()) * TARGET_SHARE - sound - CONTAINER_BPS;
        let floor_bps = match frame_limit {
            Some(HD_720) => HD_720_FLOOR_BPS,
            _ => FLOOR_BPS,
        };
        if budget < floor_bps as f64 {
            return Err(LimitRefusal::TooLow);
        }
        // Une vidéo déjà légère n'est pas gonflée jusqu'à la limite.
        let own_rate = rate(source.video_bytes).max(floor_bps as f64);
        Ok(BitratePlan {
            video_bps: budget.min(own_rate) as u64,
            floor_bps,
            seconds,
            limit: self,
        })
    }
}

/// Le débit d'un essai d'encodage.
#[derive(Clone, Copy, Debug)]
pub struct BitratePlan {
    pub video_bps: u64,
    floor_bps: u64,
    seconds: f64,
    limit: WeightLimit,
}

impl BitratePlan {
    pub fn fits(self, file_bytes: u64) -> bool {
        file_bytes <= self.limit.max_bytes()
    }

    /// L'essai suivant : le débit baisse de ce que le fichier a pris en trop, marge comprise, sans
    /// descendre sous la moitié du plancher.
    pub fn lighter(self, file_bytes: u64) -> Self {
        let target = self.limit.max_bytes() as f64 * TARGET_SHARE;
        let excess_bps = (file_bytes as f64 - target).max(0.0) * BITS_PER_BYTE / self.seconds;
        let video_bps = (self.video_bps as f64 - excess_bps) as u64;
        Self {
            video_bps: video_bps.max(self.floor_bps / 2),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: i64 = 1_000_000;

    fn source(seconds: i64, video_bytes: u64, audio_bytes: u64) -> SourceMeasure {
        SourceMeasure {
            duration_us: seconds * SECOND,
            video_bytes,
            audio_bytes,
        }
    }

    fn limit(megabytes: u32) -> WeightLimit {
        WeightLimit::new(megabytes).expect("limite")
    }

    #[test]
    fn a_megabyte_is_a_million_bytes_and_zero_is_no_limit() {
        assert_eq!(WeightLimit::new(0), None);
        assert_eq!(limit(25).max_bytes(), 25_000_000);
    }

    #[test]
    fn the_rate_comes_from_the_limit_the_duration_and_the_sound() {
        // 4 min 12 s, 310 Mo, son recopié à 96 kbit/s.
        let measured = source(252, 307_000_000, 3_024_000);
        let copied = limit(25).plan(measured, None, None).expect("débit");
        // 25 000 000 × 8 ÷ 252 × 0,95 − 96 000 − 10 000.
        assert_eq!(copied.video_bps, 647_968);

        let encoded = limit(25).plan(measured, Some(64_000), None).expect("débit");
        assert_eq!(encoded.video_bps, 679_968);
    }

    #[test]
    fn a_light_video_is_not_inflated_up_to_the_limit() {
        let light = source(10, 1_000_000, 0);
        let plan = limit(500).plan(light, None, None).expect("débit");
        assert_eq!(plan.video_bps, 800_000, "son propre débit");
        // Presque immobile : le plancher, pas moins.
        let still = source(10, 1_000, 0);
        let plan = limit(500).plan(still, None, None).expect("débit");
        assert_eq!(plan.video_bps, FLOOR_BPS);
    }

    #[test]
    fn below_the_floor_of_its_definition_the_limit_is_refused() {
        // 1 Mo pour une heure.
        let hour = source(3600, 900_000_000, 43_000_000);
        assert_eq!(
            limit(1).plan(hour, None, None).map(|plan| plan.video_bps),
            Err(LimitRefusal::TooLow)
        );
        // 1 Mo pour 40 s : 180 000 bit/s, assez en 720p seulement.
        let short = source(40, 50_000_000, 0);
        assert!(limit(1).plan(short, None, Some(HD_720)).is_ok());
        assert_eq!(
            limit(1).plan(short, None, None).map(|plan| plan.video_bps),
            Err(LimitRefusal::TooLow)
        );
    }

    #[test]
    fn an_unknown_duration_is_refused_without_dividing() {
        for duration in [0, -1] {
            let unknown = SourceMeasure {
                duration_us: duration,
                video_bytes: 1,
                audio_bytes: 1,
            };
            assert_eq!(
                limit(25)
                    .plan(unknown, None, None)
                    .map(|plan| plan.video_bps),
                Err(LimitRefusal::UnknownDuration)
            );
        }
    }

    #[test]
    fn a_file_over_the_limit_lowers_the_next_rate() {
        let plan = limit(1)
            .plan(source(4, 8_000_000, 0), None, None)
            .expect("débit");
        assert!(plan.fits(1_000_000));
        assert!(!plan.fits(1_000_001));
        // 100 000 octets au-dessus des 950 000 visés, sur 4 s : 200 000 bit/s de moins.
        assert_eq!(plan.lighter(1_050_000).video_bps, plan.video_bps - 200_000);
        assert_eq!(plan.lighter(90_000_000).video_bps, FLOOR_BPS / 2);
    }
}
