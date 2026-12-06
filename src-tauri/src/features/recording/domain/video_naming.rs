// Nom d'une vidéo : la date et l'heure du démarrage, avec « (2) », « (3)… » quand le nom est pris.
// Règle pure (aucun accès aux fichiers) : l'appelant donne les noms déjà présents dans le dossier.

/// Date et heure locales du démarrage, à la minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalMoment {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Choisit le nom d'une nouvelle vidéo sans jamais reprendre celui d'une vidéo existante.
pub struct VideoNaming;

impl VideoNaming {
    /// Nom `AAAA-MM-JJ HH-MM.mp4`, ou `AAAA-MM-JJ HH-MM (n).mp4` (n ≥ 2) si ce nom est déjà pris.
    /// Windows ne distingue pas majuscules et minuscules : la comparaison non plus.
    pub fn free_name(moment: LocalMoment, existing: &[String]) -> String {
        let stem = Self::stem(moment);
        let first = format!("{stem}.mp4");
        if !Self::is_taken(&first, existing) {
            return first;
        }
        (2u32..)
            .map(|number| format!("{stem} ({number}).mp4"))
            .find(|candidate| !Self::is_taken(candidate, existing))
            .expect("la suite des numéros est infinie")
    }

    fn stem(moment: LocalMoment) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}-{:02}",
            moment.year, moment.month, moment.day, moment.hour, moment.minute
        )
    }

    fn is_taken(candidate: &str, existing: &[String]) -> bool {
        existing
            .iter()
            .any(|name| name.to_lowercase() == candidate.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOMENT: LocalMoment = LocalMoment {
        year: 2026,
        month: 12,
        day: 6,
        hour: 14,
        minute: 32,
    };

    #[test]
    fn name_follows_date_and_time() {
        assert_eq!(VideoNaming::free_name(MOMENT, &[]), "2026-12-06 14-32.mp4");
    }

    #[test]
    fn taken_name_gets_the_next_number() {
        let existing = vec![
            "2026-12-06 14-32.mp4".to_string(),
            "2026-12-06 14-32 (2).mp4".to_string(),
        ];
        assert_eq!(
            VideoNaming::free_name(MOMENT, &existing),
            "2026-12-06 14-32 (3).mp4"
        );
    }

    #[test]
    fn comparison_ignores_case() {
        let existing = vec!["2026-12-06 14-32.MP4".to_string()];
        assert_eq!(
            VideoNaming::free_name(MOMENT, &existing),
            "2026-12-06 14-32 (2).mp4"
        );
    }
}
