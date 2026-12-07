// Les préréglages du créateur : un nom validé, un contenu, et la liste qui en garde les règles
// (nom unique sans tenir compte des majuscules, 20 au plus « Tutoriel » compris). « Tutoriel » est écrit
// dans le code (`presets`) : il n'est jamais dans cette liste, donc jamais écrit dans `presets.json`.
// Pur calcul, sans disque ni fenêtre : se teste sans écran.

use std::io;

use serde::{Deserialize, Serialize};

use super::appearance::Appearance;
use super::presets::{Preset, TUTORIAL_PRESET_NAME};

/// Nombre de préréglages au plus, « Tutoriel » compris.
pub const MAX_PRESETS: usize = 20;
/// Longueur d'un nom, en caractères, une fois les espaces du début et de la fin retirés.
pub const MAX_NAME_CHARS: usize = 40;

/// Pourquoi un préréglage est refusé. Le message est celui que voit le créateur : aucun détail technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetError {
    EmptyName,
    NameTooLong,
    ControlCharacter,
    NameTaken,
    TooMany,
    InvalidContent,
    /// « Tutoriel » est écrit dans le code : il ne se met pas à jour.
    Protected,
    NotFound,
}

impl PresetError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyName => "Donnez un nom à ce préréglage.",
            Self::NameTooLong => "Ce nom est trop long : 40 caractères au plus.",
            Self::ControlCharacter => {
                "Ce nom ne peut pas contenir de retour à la ligne ni de caractère spécial."
            }
            Self::NameTaken => "Ce nom est déjà pris. Choisissez-en un autre.",
            Self::TooMany => {
                "20 préréglages au plus sont possibles, « Tutoriel » compris. Supprimez-en un d'abord."
            }
            Self::InvalidContent => "Ces réglages ne peuvent pas être enregistrés.",
            Self::Protected => {
                "« Tutoriel » ne peut pas être modifié. Enregistrez vos réglages sous un autre nom."
            }
            Self::NotFound => "Ce préréglage n'existe plus.",
        }
    }
}

/// Un nom de préréglage valide : 1 à 40 caractères, sans caractère de contrôle, espaces du début et de la fin retirés.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetName(String);

impl PresetName {
    pub fn parse(raw: &str) -> Result<Self, PresetError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(PresetError::EmptyName);
        }
        if name.chars().any(char::is_control) {
            return Err(PresetError::ControlCharacter);
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(PresetError::NameTooLong);
        }
        Ok(Self(name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// La forme comparée : deux noms qui ne diffèrent que par les majuscules sont le même nom.
    fn key(&self) -> String {
        self.0.to_lowercase()
    }
}

/// Les cinq interrupteurs d'effet, dans l'ordre du panneau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectSwitches {
    pub ring: bool,
    pub click_effects: bool,
    pub key_display: bool,
    pub spotlight: bool,
    pub camera: bool,
}

/// Ce qu'un préréglage du créateur garde : les interrupteurs d'effet, l'apparence (sans le dossier des
/// vidéos ni la caméra utilisée, qui sont dans les réglages), le son du PC et les sous-titres. Le micro
/// choisi reste commun à tous les préréglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetContent {
    pub effects: EffectSwitches,
    pub appearance: Appearance,
    pub system_sound: bool,
    pub captions: bool,
}

impl PresetContent {
    /// Un fichier modifié à la main peut porter des valeurs hors bornes : le contenu est alors refusé.
    fn is_within_bounds(&self) -> bool {
        self.appearance.is_within_bounds()
    }

    /// Les effets sont montrés dès qu'un des trois effets de base est actif (comme `Preset::has_effects`).
    pub fn has_effects(&self) -> bool {
        self.effects.ring || self.effects.click_effects || self.effects.key_display
    }
}

/// Un préréglage du créateur : son nom (déjà validé) et son contenu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedPreset {
    pub name: String,
    pub content: PresetContent,
}

/// La liste des préréglages du créateur, dans l'ordre de création. « Tutoriel » n'y est pas : il est
/// toujours présent, en tête, et compte dans la limite.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresetBook {
    customs: Vec<NamedPreset>,
}

impl PresetBook {
    /// Les préréglages du créateur, dans l'ordre de création.
    pub fn customs(&self) -> &[NamedPreset] {
        &self.customs
    }

    /// Les noms à montrer : « Tutoriel » d'abord, puis ceux du créateur.
    pub fn names(&self) -> Vec<String> {
        std::iter::once(TUTORIAL_PRESET_NAME.to_string())
            .chain(self.customs.iter().map(|preset| preset.name.clone()))
            .collect()
    }

    /// Ajoute un préréglage sous ce nom. Rien n'est écrasé : un nom déjà pris est refusé, « Tutoriel » compris.
    pub fn create(&mut self, raw_name: &str, content: PresetContent) -> Result<(), PresetError> {
        let name = PresetName::parse(raw_name)?;
        if !content.is_within_bounds() {
            return Err(PresetError::InvalidContent);
        }
        if self.is_taken(&name) {
            return Err(PresetError::NameTaken);
        }
        if self.customs.len() + 1 >= MAX_PRESETS {
            return Err(PresetError::TooMany);
        }
        self.customs.push(NamedPreset {
            name: name.0,
            content,
        });
        Ok(())
    }

    /// Le contenu du préréglage de ce nom (exact), « Tutoriel » compris.
    pub fn content_of(&self, name: &str) -> Option<PresetContent> {
        if name == TUTORIAL_PRESET_NAME {
            return Some(Preset::tutorial().content());
        }
        self.customs
            .iter()
            .find(|preset| preset.name == name)
            .map(|preset| preset.content)
    }

    /// Remplace le contenu d'un préréglage du créateur (« Mettre à jour »). « Tutoriel » est refusé.
    pub fn update(&mut self, name: &str, content: PresetContent) -> Result<(), PresetError> {
        if name == TUTORIAL_PRESET_NAME {
            return Err(PresetError::Protected);
        }
        if !content.is_within_bounds() {
            return Err(PresetError::InvalidContent);
        }
        let preset = self
            .customs
            .iter_mut()
            .find(|preset| preset.name == name)
            .ok_or(PresetError::NotFound)?;
        preset.content = content;
        Ok(())
    }

    /// Renomme un préréglage du créateur, avec les mêmes règles de nom qu'à la création. Le nouveau nom
    /// peut ne différer de l'ancien que par les majuscules ; un nom pris par un autre est refusé et
    /// l'ancien nom reste. « Tutoriel » est refusé. Rend le nom retenu (espaces retirés).
    pub fn rename(&mut self, name: &str, raw_new_name: &str) -> Result<String, PresetError> {
        if name == TUTORIAL_PRESET_NAME {
            return Err(PresetError::Protected);
        }
        let new_name = PresetName::parse(raw_new_name)?;
        let index = self
            .customs
            .iter()
            .position(|preset| preset.name == name)
            .ok_or(PresetError::NotFound)?;
        if self.is_taken_by_other(&new_name, index) {
            return Err(PresetError::NameTaken);
        }
        self.customs[index].name = new_name.0.clone();
        Ok(new_name.0)
    }

    /// Retire un préréglage du créateur. « Tutoriel » est refusé.
    pub fn delete(&mut self, name: &str) -> Result<(), PresetError> {
        if name == TUTORIAL_PRESET_NAME {
            return Err(PresetError::Protected);
        }
        let index = self
            .customs
            .iter()
            .position(|preset| preset.name == name)
            .ok_or(PresetError::NotFound)?;
        self.customs.remove(index);
        Ok(())
    }

    fn is_taken(&self, name: &PresetName) -> bool {
        self.is_taken_by_other(name, usize::MAX)
    }

    /// Pris par « Tutoriel » ou par un préréglage autre que celui de cet indice.
    fn is_taken_by_other(&self, name: &PresetName, own_index: usize) -> bool {
        let key = name.key();
        key == TUTORIAL_PRESET_NAME.to_lowercase()
            || self
                .customs
                .iter()
                .enumerate()
                .any(|(index, preset)| index != own_index && preset.name.to_lowercase() == key)
    }
}

/// Ce que la lecture de `presets.json` a donné.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedPresets {
    pub book: PresetBook,
    /// Au moins une entrée (ou le fichier entier) était inutilisable et a été écartée.
    pub has_discarded: bool,
}

/// Pourquoi la liste n'a pas pu être écrite.
#[derive(Debug)]
pub enum PresetSaveError {
    /// Le fichier n'a pas pu être lu au lancement : il n'est jamais réécrit, pour ne rien écraser.
    NotRead,
    /// L'écriture sur le disque a échoué.
    Disk(io::Error),
}

/// Où les préréglages du créateur sont gardés (fichier en production, doublure dans les tests).
pub trait PresetsStore: Send + Sync {
    /// Ne plante jamais : une entrée abîmée est écartée seule, les autres restent.
    fn load(&self) -> LoadedPresets;
    fn save(&self, book: &PresetBook) -> io::Result<()>;
    /// Comme `save`, mais dit pourquoi l'écriture n'a pas abouti. Par défaut, c'est une erreur du disque.
    fn save_checked(&self, book: &PresetBook) -> Result<(), PresetSaveError> {
        self.save(book).map_err(PresetSaveError::Disk)
    }
}
