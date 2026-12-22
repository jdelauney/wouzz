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
/// Profil fourni par la spec, pas encore proposé : son nom est déjà réservé.
const RESERVED_NAME: &str = "Taille maximale";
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
            Self::TooMany => "20 profils personnels au plus sont possibles.",
            Self::InvalidSettings => "Ces réglages ne peuvent pas être enregistrés.",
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
        if !profile.settings.is_within_bounds() || ExportProfile::by_id(&profile.base).is_none() {
            return Err(ProfileError::InvalidSettings);
        }
        if self.is_taken(&name) {
            return Err(ProfileError::NameTaken);
        }
        if self.personals.len() >= MAX_PERSONAL_PROFILES {
            return Err(ProfileError::TooMany);
        }
        let id = format!("{PERSONAL_PREFIX}{name}");
        self.personals.push(PersonalProfile { name, ..profile });
        Ok(id)
    }

    /// Sans tenir compte des majuscules, noms des profils fournis compris.
    fn is_taken(&self, name: &str) -> bool {
        let key = name.to_lowercase();
        let provided = ExportProfile::ALL.iter().map(|profile| profile.label);
        provided
            .chain([RESERVED_NAME])
            .chain(self.personals.iter().map(|profile| profile.name.as_str()))
            .any(|taken| taken.to_lowercase() == key)
    }
}

fn listed(profile: &PersonalProfile) -> Option<ListedProfile> {
    Some(ListedProfile {
        id: format!("{PERSONAL_PREFIX}{}", profile.name),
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
