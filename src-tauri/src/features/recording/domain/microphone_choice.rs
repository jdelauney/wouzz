// Le micro de la voix : celui que le créateur a choisi dans le panneau, ou le micro par défaut de
// Windows. Le choix est lu au démarrage de chaque enregistrement (jamais pendant) et gardé dans les
// réglages. La liste des micros branchés est une copie : un autre fil l'énumère (WASAPI, COM, parfois
// lent) et la dépose ici ; le panneau et l'enregistreur n'en lisent que la copie, sans attente.
// Le choix venu du panneau est une liste blanche : « par défaut » ou l'identifiant d'un micro de la liste.

use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

/// Longueurs maximales gardées dans `settings.json` : un fichier modifié à la main ne gonfle rien.
pub const MAX_MICROPHONE_ID_LEN: usize = 512;
pub const MAX_MICROPHONE_NAME_LEN: usize = 256;

/// Un micro branché : son identifiant Windows (stable d'un lancement à l'autre) et son nom affiché.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrophoneEntry {
    pub id: String,
    pub name: String,
}

impl MicrophoneEntry {
    pub fn is_within_limits(&self) -> bool {
        self.id.chars().count() <= MAX_MICROPHONE_ID_LEN
            && self.name.chars().count() <= MAX_MICROPHONE_NAME_LEN
    }
}

/// Le micro de la voix : le défaut de Windows, ou un micro précis.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MicrophoneChoice {
    #[default]
    Default,
    Device(MicrophoneEntry),
}

impl MicrophoneChoice {
    /// Le choix gardé dans les réglages ; absent, c'est le micro par défaut.
    pub fn from_setting(setting: Option<MicrophoneEntry>) -> Self {
        setting.map_or(Self::Default, Self::Device)
    }

    pub fn entry(&self) -> Option<&MicrophoneEntry> {
        match self {
            Self::Default => None,
            Self::Device(entry) => Some(entry),
        }
    }

    pub fn id(&self) -> Option<&str> {
        self.entry().map(|entry| entry.id.as_str())
    }
}

/// Pourquoi un choix venu du panneau est refusé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceRefused {
    /// Identifiant plus long que `MAX_MICROPHONE_ID_LEN`.
    TooLong,
    /// Identifiant absent de la liste en cours (micro débranché, page périmée, valeur inventée).
    Unknown,
}

/// Deux micros de même nom (deux casques identiques) se distinguent par « (2) », « (3) » : le nom
/// est aussi borné, pour rester dans les limites des réglages. L'ordre de Windows est gardé ; un
/// identifiant trop long est écarté.
pub fn distinguish_names(devices: Vec<MicrophoneEntry>) -> Vec<MicrophoneEntry> {
    let mut seen: Vec<(String, usize)> = Vec::new();
    let mut listed = Vec::with_capacity(devices.len());
    for device in devices {
        if device.id.chars().count() > MAX_MICROPHONE_ID_LEN {
            continue;
        }
        let base: String = device
            .name
            .chars()
            .take(MAX_MICROPHONE_NAME_LEN - 8)
            .collect();
        let count = match seen.iter_mut().find(|(name, _)| *name == base) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                seen.push((base.clone(), 1));
                1
            }
        };
        let name = if count == 1 {
            base
        } else {
            format!("{base} ({count})")
        };
        listed.push(MicrophoneEntry { name, ..device });
    }
    listed
}

#[derive(Default)]
struct State {
    choice: MicrophoneChoice,
    devices: Vec<MicrophoneEntry>,
    /// Vrai dès qu'une liste a été déposée : avant, « liste vide » veut dire « pas encore lue ».
    is_loaded: bool,
}

/// Ce que le panneau montre des micros, lu d'un seul coup (une seule prise du verrou).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrophoneState {
    pub devices: Vec<MicrophoneEntry>,
    pub is_loaded: bool,
    pub choice: MicrophoneChoice,
}

impl MicrophoneState {
    /// Le micro choisi n'est plus dans la liste (débranché) : la voix ira au micro par défaut.
    /// Faux tant que la liste n'a pas été lue, pour ne pas le déclarer absent à tort.
    pub fn is_choice_missing(&self) -> bool {
        self.is_loaded
            && self
                .choice
                .id()
                .is_some_and(|id| !self.devices.iter().any(|device| device.id == id))
    }
}

/// Le choix du micro et la copie de la liste, partagés entre le panneau, les réglages et l'enregistreur.
/// Chaque verrou ne dure que le temps d'une copie : jamais d'énumération ni d'écriture disque dedans.
#[derive(Clone, Default)]
pub struct MicrophoneOption {
    state: Arc<Mutex<State>>,
}

impl MicrophoneOption {
    /// Au lancement : le choix retrouvé dans les réglages, la liste encore vide.
    pub fn with_choice(choice: MicrophoneChoice) -> Self {
        let state = State {
            choice,
            ..State::default()
        };
        Self {
            state: Arc::new(Mutex::new(state)),
        }
    }

    pub fn choice(&self) -> MicrophoneChoice {
        self.lock().choice.clone()
    }

    pub fn devices(&self) -> Vec<MicrophoneEntry> {
        self.lock().devices.clone()
    }

    /// Le choix et la liste, lus ensemble.
    pub fn state(&self) -> MicrophoneState {
        let state = self.lock();
        MicrophoneState {
            devices: state.devices.clone(),
            is_loaded: state.is_loaded,
            choice: state.choice.clone(),
        }
    }

    /// Dépose la liste fraîchement énumérée (noms distingués, identifiants bornés). Rend `true` si
    /// elle diffère de la précédente (ou si c'est la première) : seul ce cas vaut une republication.
    pub fn replace_devices(&self, devices: Vec<MicrophoneEntry>) -> bool {
        let devices = distinguish_names(devices);
        let mut state = self.lock();
        let has_changed = !state.is_loaded || state.devices != devices;
        state.devices = devices;
        state.is_loaded = true;
        has_changed
    }

    /// Applique le choix du panneau : `None` pour le micro par défaut, sinon un identifiant de la
    /// liste en cours. Le nom vient de la liste, jamais de la page.
    pub fn choose(&self, id: Option<&str>) -> Result<MicrophoneChoice, ChoiceRefused> {
        let mut state = self.lock();
        let choice = match id {
            None => MicrophoneChoice::Default,
            Some(id) if id.chars().count() > MAX_MICROPHONE_ID_LEN => {
                return Err(ChoiceRefused::TooLong);
            }
            Some(id) => {
                let entry = state.devices.iter().find(|device| device.id == id);
                MicrophoneChoice::Device(entry.ok_or(ChoiceRefused::Unknown)?.clone())
            }
        };
        state.choice = choice.clone();
        Ok(choice)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str) -> MicrophoneEntry {
        MicrophoneEntry {
            id: id.to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn same_names_are_distinguished_by_a_number() {
        let listed = distinguish_names(vec![
            entry("a", "Casque USB"),
            entry("b", "Rode NT-USB"),
            entry("c", "Casque USB"),
            entry("d", "Casque USB"),
        ]);
        let names: Vec<_> = listed.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Casque USB",
                "Rode NT-USB",
                "Casque USB (2)",
                "Casque USB (3)"
            ]
        );
    }

    #[test]
    fn choice_must_be_default_or_a_listed_microphone() {
        let option = MicrophoneOption::default();
        option.replace_devices(vec![entry("usb-1", "Rode NT-USB")]);
        assert_eq!(option.choose(None), Ok(MicrophoneChoice::Default));
        let chosen = option.choose(Some("usb-1")).unwrap();
        assert_eq!(chosen.id(), Some("usb-1"));
        assert_eq!(option.choose(Some("inconnu")), Err(ChoiceRefused::Unknown));
        // Un choix refusé ne change rien.
        assert_eq!(option.choice().id(), Some("usb-1"));
    }

    #[test]
    fn choice_missing_from_the_list_is_only_reported_once_the_list_is_read() {
        let option =
            MicrophoneOption::with_choice(MicrophoneChoice::Device(entry("usb-1", "Rode NT-USB")));
        assert!(!option.state().is_choice_missing());
        assert!(option.replace_devices(vec![entry("cam-1", "Webcam")]));
        assert!(option.state().is_choice_missing());
        // Rebranché : il redevient le micro de la vidéo suivante, sans le rechoisir.
        assert!(option.replace_devices(vec![entry("cam-1", "Webcam"), entry("usb-1", "Rode")]));
        assert!(!option.state().is_choice_missing());
        // Une liste identique ne vaut pas de republication.
        assert!(!option.replace_devices(vec![entry("cam-1", "Webcam"), entry("usb-1", "Rode")]));
    }

    #[test]
    fn default_choice_is_never_missing() {
        let option = MicrophoneOption::default();
        option.replace_devices(Vec::new());
        assert!(!option.state().is_choice_missing());
        assert!(option.state().is_loaded);
    }

    #[test]
    fn too_long_identifier_is_refused() {
        let option = MicrophoneOption::default();
        let id = "x".repeat(MAX_MICROPHONE_ID_LEN + 1);
        assert_eq!(option.choose(Some(&id)), Err(ChoiceRefused::TooLong));
    }

    #[test]
    fn too_long_identifier_is_left_out_of_the_list() {
        let option = MicrophoneOption::default();
        let id = "x".repeat(MAX_MICROPHONE_ID_LEN + 1);
        option.replace_devices(vec![entry(&id, "Micro de la webcam")]);
        assert!(option.devices().is_empty());
    }
}
