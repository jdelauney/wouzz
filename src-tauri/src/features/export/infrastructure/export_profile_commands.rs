// Les profils dans la fenêtre du choix : ce que la page en affiche, et « Enregistrer ce profil ». La
// page envoie un nom, l'identifiant du profil personnalisé et des valeurs de listes fermées.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use super::export_profiles_store::ExportProfilesStore;
use super::export_window::{CHOICE_REFUSED, EXPORT_CHOICE_LABEL, ExportChoiceWindow};
use crate::features::export::domain::export_choice::parse_settings;
use crate::features::export::domain::export_profile_book::{
    ExportProfileBook, ListedProfile, PersonalProfile,
};
use crate::features::export::domain::profile_settings::ProfileSettings;

/// Un profil tel que la page l'affiche.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    id: String,
    label: String,
    usage: String,
    effect: String,
    is_personal: bool,
    /// Les valeurs de départ de « Personnaliser ».
    settings: ProfileSettings,
}

impl From<ListedProfile> for ProfileView {
    fn from(profile: ListedProfile) -> Self {
        let (usage, effect) = if profile.is_personal {
            (
                format!("Personnel, à partir de « {} »", profile.base.label),
                profile.settings.describe(),
            )
        } else {
            (
                profile.base.usage.to_string(),
                profile.base.effect.to_string(),
            )
        };
        Self {
            id: profile.id,
            label: profile.label,
            usage,
            effect,
            is_personal: profile.is_personal,
            settings: profile.settings,
        }
    }
}

/// Les profils fournis puis les personnels.
pub(super) fn profile_views(book: &ExportProfileBook) -> Vec<ProfileView> {
    book.all().into_iter().map(ProfileView::from).collect()
}

#[derive(Deserialize)]
pub struct SaveRequest {
    name: String,
    /// Le profil personnalisé : le nouveau garde les réglages propres à son profil de départ.
    profile: String,
    settings: Value,
}

/// La liste à jour et le profil enregistré, à sélectionner.
#[derive(Serialize)]
pub struct SavedProfiles {
    profiles: Vec<ProfileView>,
    selected: String,
}

/// « Enregistrer ce profil ». Refusé, rien n'est écrit et la page garde la saisie.
#[tauri::command]
pub async fn save_export_profile(
    window: tauri::Window,
    request: SaveRequest,
    choices: State<'_, ExportChoiceWindow>,
    store: State<'_, ExportProfilesStore>,
) -> Result<SavedProfiles, String> {
    if window.label() != EXPORT_CHOICE_LABEL {
        return Err(CHOICE_REFUSED.into());
    }
    let base = choices
        .offered_profile(&request.profile)
        .ok_or(CHOICE_REFUSED)?
        .base;
    let settings = parse_settings(request.settings).ok_or(CHOICE_REFUSED)?;
    let profile = PersonalProfile {
        name: request.name,
        base: base.id.to_string(),
        settings,
    };
    let (book, selected) = store.add(profile).map_err(|error| {
        if let super::export_profiles_store::ProfileSaveError::Disk(reason) = &error {
            eprintln!("export : profil non enregistré : {reason}");
        }
        error.message().to_string()
    })?;
    let profiles = profile_views(&book);
    choices.offer(book);
    Ok(SavedProfiles { profiles, selected })
}
