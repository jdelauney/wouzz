// La limite de poids, vérifiée tant que la fenêtre du choix est ouverte : refusée, la page le dit à
// côté du champ et le cœur attend un autre choix, autant de fois qu'il le faut.

use serde::Serialize;
use tauri::Emitter;

use super::export_error::ExportError;
use super::export_window::{ChoiceDialog, EXPORT_CHOICE_LABEL};
use crate::features::export::domain::export_choice::ExportChoice;

/// Envoyé à la fenêtre quand la vérification commence, puis si la limite est refusée.
const EVENT_LIMIT_CHECK: &str = "export-limit-check";

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum LimitCheck {
    Checking,
    Refused { message: &'static str },
}

/// Ces refus se corrigent par un autre choix ; les autres échecs arrêtent l'export.
fn is_correctable(error: ExportError) -> bool {
    matches!(
        error,
        ExportError::LimitTooLow | ExportError::UnknownDuration
    )
}

/// Vérifie `choice`, puis chaque choix suivant, jusqu'à en accepter un. `ask_again` reçoit le refus et
/// rend le nouveau choix ; `None` : le créateur a renoncé.
pub(super) fn until_accepted<T>(
    mut choice: ExportChoice,
    mut check: impl FnMut(&ExportChoice) -> Result<T, ExportError>,
    mut ask_again: impl FnMut(ExportError) -> Option<ExportChoice>,
) -> Result<Option<(ExportChoice, T)>, ExportError> {
    loop {
        match check(&choice) {
            Ok(checked) => return Ok(Some((choice, checked))),
            Err(error) if is_correctable(error) => match ask_again(error) {
                Some(next) => choice = next,
                None => return Ok(None),
            },
            Err(error) => return Err(error),
        }
    }
}

impl ChoiceDialog {
    /// La vidéo va être lue : la fenêtre revient aux profils (après un téléchargement) et le dit.
    pub(super) fn show_checking(&self) {
        self.windows.leave_tool();
        self.announce_check(LimitCheck::Checking);
    }

    /// Affiche le refus et attend un autre choix ; `None` si le créateur renonce.
    pub(super) fn choice_after_refusal(&self, refusal: ExportError) -> Option<ExportChoice> {
        // Rouvrir AVANT d'annoncer : la réponse de la page doit être acceptée.
        self.windows.reopen();
        self.announce_check(LimitCheck::Refused {
            message: refusal.message(),
        });
        self.choice()
    }

    fn announce_check(&self, check: LimitCheck) {
        let sent = self
            .windows
            .controls
            .app
            .emit_to(EXPORT_CHOICE_LABEL, EVENT_LIMIT_CHECK, check);
        if sent.is_err() {
            eprintln!("export : vérification de la limite non annoncée");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::export::domain::export_choice::ExportSource;
    use crate::features::export::domain::export_profile::ExportProfile;

    fn choice(profile_id: &str) -> ExportChoice {
        ExportChoice {
            profile_id: profile_id.to_string(),
            recipe: ExportProfile::MAX_SIZE.recipe(),
            source: ExportSource::Original,
        }
    }

    #[test]
    fn a_refused_limit_waits_for_another_choice_as_often_as_needed() {
        for refusal in [ExportError::LimitTooLow, ExportError::UnknownDuration] {
            let mut tries = 0;
            let mut refusals = Vec::new();

            let accepted = until_accepted(
                choice("premier"),
                |current| match current.profile_id.as_str() {
                    "bon" => Ok(current.profile_id.len()),
                    _ => Err(refusal),
                },
                |error| {
                    refusals.push(error);
                    tries += 1;
                    Some(choice(if tries < 3 { "encore" } else { "bon" }))
                },
            );

            let (kept, checked) = accepted.expect("accepté").expect("choix");
            assert_eq!((kept.profile_id.as_str(), checked), ("bon", 3));
            assert_eq!(refusals, [refusal; 3]);
        }
    }

    #[test]
    fn giving_up_or_another_failure_ends_the_wait() {
        let refused = |_: &ExportChoice| Err::<(), _>(ExportError::LimitTooLow);
        let given_up = until_accepted(choice("a"), refused, |_| None);
        assert_eq!(given_up, Ok(None));

        let failed = until_accepted(
            choice("a"),
            |_| Err::<(), _>(ExportError::VideoNotFound),
            |_| panic!("rien à redemander"),
        );
        assert_eq!(failed, Err(ExportError::VideoNotFound));
    }
}
