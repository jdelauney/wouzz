// Les profils dans la fenêtre du choix : ce que la page en affiche, « Enregistrer ce profil », puis
// « Mettre à jour », « Renommer » et « Supprimer ». La page envoie un nom, un identifiant de profil et
// des valeurs de listes fermées.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use super::export_profiles_store::{ExportProfilesStore, ProfileSaveError};
use super::export_window::{CHOICE_REFUSED, EXPORT_CHOICE_LABEL, ExportChoiceWindow};
use crate::features::export::domain::export_choice::parse_settings;
use crate::features::export::domain::export_profile::ExportProfile;
use crate::features::export::domain::export_profile_book::{
    ExportProfileBook, ListedProfile, PersonalProfile,
};
use crate::features::export::domain::profile_settings::ProfileSettings;
use crate::features::settings::SettingsService;

const NOT_UPDATED: &str = "Le profil n'a pas pu être mis à jour. Vos réglages sont toujours là : réessayez, ou exportez sans l'enregistrer.";
const NOT_RENAMED: &str = "Le profil n'a pas pu être renommé. Réessayez.";
const NOT_DELETED: &str = "Le profil n'a pas pu être supprimé. Réessayez.";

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

#[derive(Deserialize)]
pub struct UpdateRequest {
    profile: String,
    settings: Value,
}

#[derive(Deserialize)]
pub struct RenameRequest {
    profile: String,
    name: String,
}

/// La liste à jour et le profil à sélectionner à la place de celui qu'on vient de changer.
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
    let (book, selected) = store
        .add(profile)
        .map_err(|error| refusal(&error, error.message()))?;
    Ok(publish(&choices, book, selected))
}

/// « Mettre à jour » un profil personnel avec les réglages en cours.
#[tauri::command]
pub async fn update_export_profile(
    window: tauri::Window,
    request: UpdateRequest,
    choices: State<'_, ExportChoiceWindow>,
    store: State<'_, ExportProfilesStore>,
) -> Result<SavedProfiles, String> {
    check_offered(&window, &choices, &request.profile)?;
    let settings = parse_settings(request.settings).ok_or(CHOICE_REFUSED)?;
    let book = store
        .update(&request.profile, settings)
        .map_err(|error| refusal(&error, NOT_UPDATED))?;
    Ok(publish(&choices, book, request.profile))
}

#[tauri::command]
pub async fn rename_export_profile(
    window: tauri::Window,
    request: RenameRequest,
    choices: State<'_, ExportChoiceWindow>,
    store: State<'_, ExportProfilesStore>,
    settings: State<'_, SettingsService>,
) -> Result<SavedProfiles, String> {
    check_offered(&window, &choices, &request.profile)?;
    let (book, selected) = rename_profile(&store, &settings, &request.profile, &request.name)
        .map_err(|error| refusal(&error, NOT_RENAMED))?;
    Ok(publish(&choices, book, selected))
}

/// « Supprimer », après la confirmation de la page. Les vidéos déjà exportées ne sont pas touchées.
#[tauri::command]
pub async fn delete_export_profile(
    window: tauri::Window,
    profile: String,
    choices: State<'_, ExportChoiceWindow>,
    store: State<'_, ExportProfilesStore>,
    settings: State<'_, SettingsService>,
) -> Result<SavedProfiles, String> {
    check_offered(&window, &choices, &profile)?;
    let book = delete_profile(&store, &settings, &profile)
        .map_err(|error| refusal(&error, NOT_DELETED))?;
    Ok(publish(
        &choices,
        book,
        ExportProfile::YOUTUBE.id.to_string(),
    ))
}

/// Renomme ; si c'était le dernier profil utilisé, la présélection suit.
pub fn rename_profile(
    store: &ExportProfilesStore,
    settings: &SettingsService,
    id: &str,
    name: &str,
) -> Result<(ExportProfileBook, String), ProfileSaveError> {
    let (book, renamed) = store.rename(id, name)?;
    follow_last_profile(settings, id, &renamed);
    Ok((book, renamed))
}

/// Supprime ; si c'était le dernier profil utilisé, « YouTube » prend sa place, même si un autre
/// profil reprend plus tard ce nom.
pub fn delete_profile(
    store: &ExportProfilesStore,
    settings: &SettingsService,
    id: &str,
) -> Result<ExportProfileBook, ProfileSaveError> {
    let book = store.delete(id)?;
    follow_last_profile(settings, id, ExportProfile::YOUTUBE.id);
    Ok(book)
}

/// Les profils sont déjà écrits : un échec des réglages ne fait perdre que la présélection.
fn follow_last_profile(settings: &SettingsService, from: &str, to: &str) {
    if settings.last_export_profile().as_deref() != Some(from) {
        return;
    }
    if let Err(error) = settings.save_last_export_profile(to) {
        eprintln!("export : dernier profil non gardé : {error}");
    }
}

/// Seule la fenêtre du choix, tant qu'elle propose ce profil, peut le changer.
fn check_offered(
    window: &tauri::Window,
    choices: &ExportChoiceWindow,
    id: &str,
) -> Result<(), String> {
    if window.label() != EXPORT_CHOICE_LABEL || choices.offered_profile(id).is_none() {
        return Err(CHOICE_REFUSED.into());
    }
    Ok(())
}

/// Le message du créateur ; le détail d'une panne du disque reste dans le journal.
fn refusal(error: &ProfileSaveError, disk_message: &str) -> String {
    match error {
        ProfileSaveError::Disk(reason) => {
            eprintln!("export : profils non enregistrés : {reason}");
            disk_message.to_string()
        }
        ProfileSaveError::Refused(reason) => reason.message().to_string(),
    }
}

/// « Exporter » doit connaître la nouvelle liste.
fn publish(
    choices: &ExportChoiceWindow,
    book: ExportProfileBook,
    selected: String,
) -> SavedProfiles {
    let profiles = profile_views(&book);
    choices.offer(book);
    SavedProfiles { profiles, selected }
}
