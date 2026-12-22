// Les profils proposés au créateur : les fournis, puis les siens. Ce carnet porte les règles de nom et
// de nombre. Un profil fourni n'est jamais dans la liste personnelle : rien ne peut le modifier.
// Pur calcul, sans disque ni fenêtre.

use serde::{Deserialize, Serialize};

use super::export_profile::ExportProfile;
use super::profile_settings::{ExportRecipe, ProfileSettings};

/// Profils personnels au plus, hors profils fournis.
pub const MAX_PERSONAL_PROFILES: usize = 20;
/// Longueur d'un nom, en caractères, une fois les espaces du début et de la fin retirés.
pub const MAX_PROFILE_NAME_CHARS: usize = 40;
/// Le nom entre dans celui de la vidéo exportée : Windows refuse ces caractères.
const FORBIDDEN_CHARS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
/// Sépare les identifiants personnels de ceux des profils fournis.
const PERSONAL_PREFIX: &str = "personal:";

/// Pourquoi un profil est refusé. Le message est celui que voit le créateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileError {
    EmptyName,
    NameTooLong,
    ForbiddenCharacter,
    NameTaken,
    TooMany,
    InvalidSettings,
    /// Un profil fourni, ou un profil qui n'existe plus.
    NotEditable,
}

impl ProfileError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyName => "Donnez un nom à ce profil.",
            Self::NameTooLong => "Ce nom est trop long : 40 caractères au plus.",
            Self::ForbiddenCharacter => {
                "Caractère interdit : le nom entre dans celui de la vidéo, sans \\ / : * ? \" < > | ni retour à la ligne."
            }
            Self::NameTaken => "Ce nom est déjà pris. Choisissez-en un autre.",
            Self::TooMany => {
                "20 profils personnels au plus sont possibles. Supprimez-en un d'abord."
            }
            Self::InvalidSettings => "Ces réglages ne peuvent pas être enregistrés.",
            Self::NotEditable => {
                "Ce profil ne peut pas être modifié. Fermez la fenêtre, puis réessayez."
            }
        }
    }
}

/// Un nom valide, espaces du début et de la fin retirés.
fn parse_name(raw: &str) -> Result<&str, ProfileError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(ProfileError::EmptyName);
    }
    if name
        .chars()
        .any(|c| c.is_control() || FORBIDDEN_CHARS.contains(&c))
    {
        return Err(ProfileError::ForbiddenCharacter);
    }
    if name.chars().count() > MAX_PROFILE_NAME_CHARS {
        return Err(ProfileError::NameTooLong);
    }
    Ok(name)
}

/// Un profil du créateur, tel qu'il est gardé. `base` : l'identifiant du profil fourni de départ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalProfile {
    pub name: String,
    pub base: String,
    #[serde(flatten)]
    pub settings: ProfileSettings,
}

/// Un profil de la liste, fourni ou personnel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedProfile {
    pub id: String,
    pub label: String,
    /// Le profil fourni dont il part (lui-même s'il est fourni).
    pub base: ExportProfile,
    pub settings: ProfileSettings,
    pub is_personal: bool,
}

impl ListedProfile {
    fn provided(profile: ExportProfile) -> Self {
        Self {
            id: profile.id.to_string(),
            label: profile.label.to_string(),
            base: profile,
            settings: profile.default_settings(),
            is_personal: false,
        }
    }

    /// `adjusted` : les réglages changés pour cet export seulement.
    pub fn recipe(&self, adjusted: Option<ProfileSettings>) -> ExportRecipe {
        match adjusted {
            None if !self.is_personal => self.base.recipe(),
            _ => adjusted
                .unwrap_or(self.settings)
                .recipe(self.base, &self.label),
        }
    }
}

/// Un mot qui peut désigner un profil ; qu'il existe encore se vérifie avec le carnet.
pub fn is_profile_id(id: &str) -> bool {
    ExportProfile::by_id(id).is_some()
        || id
            .strip_prefix(PERSONAL_PREFIX)
            .is_some_and(|name| parse_name(name) == Ok(name))
}

/// Les profils personnels, dans l'ordre de création.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExportProfileBook {
    personals: Vec<PersonalProfile>,
}

impl ExportProfileBook {
    pub fn personals(&self) -> &[PersonalProfile] {
        &self.personals
    }

    /// Les profils fournis, puis les personnels.
    pub fn all(&self) -> Vec<ListedProfile> {
        let provided = ExportProfile::ALL.iter().copied();
        provided
            .map(ListedProfile::provided)
            .chain(self.personals.iter().filter_map(listed))
            .collect()
    }

    pub fn find(&self, id: &str) -> Option<ListedProfile> {
        self.all().into_iter().find(|profile| profile.id == id)
    }

    /// Le dernier profil utilisé ; « YouTube » la première fois, ou s'il n'existe plus.
    pub fn preselected(&self, last_used: Option<&str>) -> ListedProfile {
        last_used
            .and_then(|id| self.find(id))
            .unwrap_or_else(|| ListedProfile::provided(ExportProfile::YOUTUBE))
    }

    /// Ajoute un profil et rend son identifiant. Rien n'est écrasé : un nom déjà pris est refusé.
    pub fn add(&mut self, profile: PersonalProfile) -> Result<String, ProfileError> {
        let name = parse_name(&profile.name)?.to_string();
        let base = ExportProfile::by_id(&profile.base);
        if !base.is_some_and(|base| fits(base, profile.settings)) {
            return Err(ProfileError::InvalidSettings);
        }
        if self.is_taken(&name, None) {
            return Err(ProfileError::NameTaken);
        }
        if self.personals.len() >= MAX_PERSONAL_PROFILES {
            return Err(ProfileError::TooMany);
        }
        let id = personal_id(&name);
        self.personals.push(PersonalProfile { name, ..profile });
        Ok(id)
    }

    /// « Mettre à jour » : le profil garde son nom, sa place et son profil de départ.
    pub fn update(&mut self, id: &str, settings: ProfileSettings) -> Result<(), ProfileError> {
        let position = self.position(id)?;
        let base = ExportProfile::by_id(&self.personals[position].base);
        if !base.is_some_and(|base| fits(base, settings)) {
            return Err(ProfileError::InvalidSettings);
        }
        self.personals[position].settings = settings;
        Ok(())
    }

    /// Renomme à la même place et rend le nouvel identifiant.
    pub fn rename(&mut self, id: &str, new_name: &str) -> Result<String, ProfileError> {
        let position = self.position(id)?;
        let name = parse_name(new_name)?;
        if self.is_taken(name, Some(position)) {
            return Err(ProfileError::NameTaken);
        }
        self.personals[position].name = name.to_string();
        Ok(personal_id(name))
    }

    pub fn delete(&mut self, id: &str) -> Result<(), ProfileError> {
        let position = self.position(id)?;
        self.personals.remove(position);
        Ok(())
    }

    /// La place d'un profil personnel. Un profil fourni n'en a pas : rien ne le modifie.
    fn position(&self, id: &str) -> Result<usize, ProfileError> {
        id.strip_prefix(PERSONAL_PREFIX)
            .and_then(|name| {
                self.personals
                    .iter()
                    .position(|profile| profile.name == name)
            })
            .ok_or(ProfileError::NotEditable)
    }

    /// Sans tenir compte des majuscules, noms des profils fournis compris. `renamed` : la place du
    /// profil renommé, pour qu'il puisse changer les majuscules de son propre nom.
    fn is_taken(&self, name: &str, renamed: Option<usize>) -> bool {
        let key = name.to_lowercase();
        let provided = ExportProfile::ALL.iter().map(|profile| profile.label);
        let others = self.personals.iter().enumerate();
        provided
            .chain(
                others
                    .filter(|(position, _)| Some(*position) != renamed)
                    .map(|(_, profile)| profile.name.as_str()),
            )
            .any(|taken| taken.to_lowercase() == key)
    }
}

/// Des réglages valides pour ce profil de départ : « Taille maximale » ne va pas sans limite.
fn fits(base: ExportProfile, settings: ProfileSettings) -> bool {
    let has_needed_limit = base != ExportProfile::MAX_SIZE || settings.max_megabytes.is_some();
    settings.is_within_bounds() && has_needed_limit
}

fn personal_id(name: &str) -> String {
    format!("{PERSONAL_PREFIX}{name}")
}

fn listed(profile: &PersonalProfile) -> Option<ListedProfile> {
    Some(ListedProfile {
        id: personal_id(&profile.name),
        label: profile.name.clone(),
        base: ExportProfile::by_id(&profile.base)?,
        settings: profile.settings,
        is_personal: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_last_profile_gives_youtube() {
        let book = ExportProfileBook::default();
        for last in [None, Some("x"), Some("personal:Intranet")] {
            assert_eq!(book.preselected(last).id, "youtube", "{last:?}");
        }
        assert_eq!(book.preselected(Some("archive")).id, "archive");
    }

    #[test]
    fn only_possible_words_are_profile_ids() {
        for id in ["youtube", "personal:Formation interne"] {
            assert!(is_profile_id(id), "{id}");
        }
        for id in ["4k", "personal:", "personal: a", "personal:a/b"] {
            assert!(!is_profile_id(id), "{id}");
        }
    }
}
