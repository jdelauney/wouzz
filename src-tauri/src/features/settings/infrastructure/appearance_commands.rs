// Les commandes que la page des Réglages appelle pour régler les effets : lire les valeurs, appliquer
// un réglage, le garder, « Rétablir » une rubrique. Le cœur reste la seule source : il borne chaque
// valeur (S5), n'obéit qu'à la fenêtre `settings`, et refuse tout pendant un enregistrement.
// Commandes asynchrones : elles ne passent jamais par le fil principal, et la session
// d'enregistrement n'est lue que sans attente (`recording_flags_now`).

use serde::Serialize;
use tauri::{AppHandle, State};

use super::preset_commands::live_settings;
use super::settings_window::SETTINGS_LABEL;
use crate::features::camera::CameraBubble;
use crate::features::recording::RecordingService;
use crate::features::recording::infrastructure::control_windows::BAR_LABEL;
use crate::features::settings::SettingsService;
use crate::features::settings::domain::appearance::{
    Appearance, PaletteEntry, Section, Setting, SettingValue, palette_entries,
};
use crate::features::settings::domain::border_color::BorderColor;
use crate::features::settings::domain::caption_style::CaptionStyle;
use crate::features::settings::domain::palette::PaletteColor;
use crate::features::settings::preset_service::PresetService;

const NOT_ALLOWED: &str = "Réglage refusé.";
const RECORDING_MESSAGE: &str = "Arrêtez l'enregistrement pour régler les effets.";
const REFUSED_VALUE_MESSAGE: &str = "Ce réglage n'accepte pas cette valeur.";
const CAPTION_STYLE_REFUSED_MESSAGE: &str =
    "La taille des sous-titres va de 24 à 120 px, l'opacité du fond de 0 à 100 %.";
const SAVE_FAILED_MESSAGE: &str =
    "Le réglage est appliqué, mais Wouzz n'a pas pu le garder : il sera perdu à la fermeture.";

/// Ce que la page reçoit : les valeurs courantes, la palette fixe des pastilles et celle du contour de
/// la bulle (la même, avec Graphite en plus, choisi par le cœur).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppearanceView {
    pub appearance: Appearance,
    pub palette: Vec<PaletteEntry>,
    pub border_palette: Vec<PaletteEntry>,
}

/// Ce que la barre reçoit : l'identifiant de la couleur courante des annotations et la palette fixe
/// (nom et valeur affichable de chaque couleur).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AnnotationColorView {
    pub current: &'static str,
    pub palette: Vec<PaletteEntry>,
}

/// Seule la fenêtre des Réglages règle quelque chose, et jamais pendant un enregistrement. Son nom vient
/// de Tauri, jamais de la page.
pub(crate) fn ensure_allowed(
    window: &tauri::Window,
    recording: &RecordingService,
) -> Result<(), String> {
    let flags = recording.recording_flags_now();
    check_allowed(
        window.label() == SETTINGS_LABEL,
        flags.is_recording || flags.is_paused,
    )
}

fn check_allowed(is_settings_window: bool, is_recording: bool) -> Result<(), String> {
    if !is_settings_window {
        return Err(NOT_ALLOWED.to_string());
    }
    if is_recording {
        return Err(RECORDING_MESSAGE.to_string());
    }
    Ok(())
}

/// Les valeurs en cours et la palette, à l'ouverture de la page.
#[tauri::command]
pub async fn appearance_view(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
) -> Result<AppearanceView, String> {
    if window.label() != SETTINGS_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    Ok(AppearanceView {
        appearance: settings.appearance_state().current(),
        palette: palette_entries(),
        border_palette: BorderColor::entries(),
    })
}

/// La couleur courante des annotations et la palette, pour la pastille de la barre d'enregistrement.
/// Lecture seule ; les Réglages y ont aussi accès par tolérance (ils lisent déjà `appearance_view`).
/// Toute autre fenêtre est refusée (le nom de la fenêtre vient de Tauri, jamais de la page).
#[tauri::command]
pub async fn annotation_color_view(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
) -> Result<AnnotationColorView, String> {
    if !may_read_annotation_color(window.label()) {
        return Err(NOT_ALLOWED.to_string());
    }
    let current = settings.appearance_state().current().annotations.color;
    Ok(annotation_color_of(current))
}

fn may_read_annotation_color(label: &str) -> bool {
    label == SETTINGS_LABEL || label == BAR_LABEL
}

fn annotation_color_of(current: PaletteColor) -> AnnotationColorView {
    AnnotationColorView {
        current: current.id(),
        palette: palette_entries(),
    }
}

/// La couleur des annotations est le seul réglage que la barre d'enregistrement peut changer, même
/// pendant un enregistrement ou une pause ; les Réglages gardent la règle commune (jamais pendant un
/// enregistrement). Toute autre fenêtre est refusée.
pub fn check_color_change_allowed(label: &str, is_recording: bool) -> Result<(), String> {
    if label == BAR_LABEL {
        return Ok(());
    }
    check_allowed(label == SETTINGS_LABEL, is_recording)
}

/// Le contrôle d'accès puis le choix, dans cet ordre : une fenêtre refusée ne change rien.
pub fn change_color_from(
    label: &str,
    is_recording: bool,
    settings: &SettingsService,
    id: &str,
) -> Result<(), String> {
    check_color_change_allowed(label, is_recording)?;
    choose_annotation_color(settings, id)
}

/// Applique la couleur choisie (une pastille de la palette, sinon refus) et la garde dans
/// `settings.json`. Si l'écriture échoue, la couleur d'avant est remise : la barre garde sa pastille.
pub fn choose_annotation_color(settings: &SettingsService, id: &str) -> Result<(), String> {
    let state = settings.appearance_state();
    let before = state.current().annotations.color;
    state
        .apply(
            Setting::AnnotationsColor,
            &SettingValue::Choice(id.to_string()),
        )
        .map_err(|_| REFUSED_VALUE_MESSAGE.to_string())?;
    if let Err(error) = settings.save_appearance() {
        // Retour à la couleur d'avant : `before` vient de la palette, l'application ne peut pas échouer.
        let _ = state.apply(
            Setting::AnnotationsColor,
            &SettingValue::Choice(before.id().to_string()),
        );
        return Err(save_failed(error));
    }
    Ok(())
}

/// Change la couleur des annotations depuis la barre (ou les Réglages) : le calque la relit au trait
/// suivant, les traits déjà tracés gardent la leur ; le préréglage passe « (modifié) » comme pour tout
/// réglage d'apparence.
#[tauri::command]
pub async fn set_annotation_color(
    window: tauri::Window,
    color: String,
    app: AppHandle,
    settings: State<'_, SettingsService>,
    presets: State<'_, PresetService>,
    recording: State<'_, RecordingService>,
) -> Result<(), String> {
    let flags = recording.recording_flags_now();
    change_color_from(
        window.label(),
        flags.is_recording || flags.is_paused,
        &settings,
        &color,
    )?;
    presets.keep_modified_flag(&settings, &live_settings(&app));
    Ok(())
}

/// Applique un réglage aussitôt (le calque le relit à l'image suivante), sans écrire le fichier : la
/// page l'appelle à chaque valeur du curseur. Rend les valeurs bornées par le cœur.
#[tauri::command]
pub async fn apply_setting(
    window: tauri::Window,
    setting: Setting,
    value: SettingValue,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
    camera: State<'_, CameraBubble>,
) -> Result<Appearance, String> {
    ensure_allowed(&window, &recording)?;
    let appearance = settings
        .appearance_state()
        .apply(setting, &value)
        .map_err(|_| REFUSED_VALUE_MESSAGE.to_string())?;
    // La forme, l'ombre et « Coller au bord » ne sont pas relues par le calque : la bulle ouverte est prévenue.
    if matches!(
        setting,
        Setting::CameraShape
            | Setting::CameraPortraitRatio
            | Setting::CameraShadow
            | Setting::CameraStickToEdge
    ) {
        apply_bubble_look(&camera);
    }
    // Le contour est pris à l'intérieur de la bulle : sa fenêtre ne change pas, la page seule se redessine.
    if matches!(
        setting,
        Setting::CameraBorderWidth | Setting::CameraBorderColor
    ) {
        refresh_bubble_look(&camera);
    }
    // L'arrondi change la découpe de la fenêtre, pas sa taille ni sa place : seule la découpe est refaite.
    if matches!(setting, Setting::CameraCorner) {
        refresh_bubble_corners(&camera);
    }
    Ok(appearance)
}

/// Garde les valeurs en cours dans `settings.json` : la page l'appelle à la fin d'un geste (curseur
/// relâché, pastille cliquée). Seule la raison technique va au journal.
#[tauri::command]
pub async fn commit_appearance(
    window: tauri::Window,
    app: AppHandle,
    settings: State<'_, SettingsService>,
    presets: State<'_, PresetService>,
    recording: State<'_, RecordingService>,
) -> Result<(), String> {
    ensure_allowed(&window, &recording)?;
    save(&settings)?;
    // « (modifié) » se garde avec les valeurs : au prochain lancement, le préréglage actif l'affiche encore.
    presets.keep_modified_flag(&settings, &live_settings(&app));
    Ok(())
}

/// « Rétablir » : la rubrique reprend les valeurs du préréglage actif, les autres ne bougent pas ; le
/// geste est fini, donc le fichier est écrit.
#[tauri::command]
pub async fn reset_section(
    window: tauri::Window,
    section: Section,
    app: AppHandle,
    settings: State<'_, SettingsService>,
    presets: State<'_, PresetService>,
    recording: State<'_, RecordingService>,
    camera: State<'_, CameraBubble>,
) -> Result<Appearance, String> {
    ensure_allowed(&window, &recording)?;
    // Les valeurs du préréglage actif : « Tutoriel » ou celles du préréglage du créateur.
    let source = presets.reset_source(&settings);
    let appearance = settings.appearance_state().reset_to(section, &source);
    // Une seule écriture : les valeurs d'apparence et, pour la bulle et l'enregistrement, la caméra et
    // le dossier remis à leur défaut.
    settings.save_reset(section).map_err(save_failed)?;
    presets.keep_modified_flag(&settings, &live_settings(&app));
    if section == Section::Camera {
        apply_bubble_look(&camera);
    }
    Ok(appearance)
}

/// Le style des sous-titres en cours, à l'ouverture de la rubrique « Sous-titres ».
#[tauri::command]
pub async fn caption_style_view(
    window: tauri::Window,
    settings: State<'_, SettingsService>,
) -> Result<CaptionStyle, String> {
    if window.label() != SETTINGS_LABEL {
        return Err(NOT_ALLOWED.to_string());
    }
    Ok(settings.caption_style())
}

/// Garde le style des sous-titres choisi (un choix = un geste fini, donc une écriture). Le cœur
/// refuse une taille ou une opacité hors bornes ; les autres champs sont des valeurs fermées, refusées à la lecture.
#[tauri::command]
pub async fn save_caption_style(
    window: tauri::Window,
    style: CaptionStyle,
    settings: State<'_, SettingsService>,
    recording: State<'_, RecordingService>,
) -> Result<CaptionStyle, String> {
    ensure_allowed(&window, &recording)?;
    if !style.is_within_bounds() {
        return Err(CAPTION_STYLE_REFUSED_MESSAGE.to_string());
    }
    settings.save_caption_style(style).map_err(save_failed)?;
    Ok(style)
}

/// La forme ou la caméra de la bulle a changé : la bulle ouverte suit. Un échec n'annule pas le réglage
/// (il est déjà gardé) : il va au journal.
pub(crate) fn apply_bubble_look(camera: &CameraBubble) {
    if let Err(reason) = camera.apply_look() {
        eprintln!("réglages : bulle caméra : {reason}");
    }
}

/// Le contour de la bulle a changé : la page se redessine, sans toucher à la fenêtre (le curseur envoie
/// une valeur à chaque cran).
fn refresh_bubble_look(camera: &CameraBubble) {
    if let Err(reason) = camera.refresh_look() {
        eprintln!("réglages : bulle caméra : {reason}");
    }
}

/// L'arrondi des coins de la bulle a changé : la découpe de sa fenêtre et la page suivent, sans la bouger.
fn refresh_bubble_corners(camera: &CameraBubble) {
    if let Err(reason) = camera.refresh_corners() {
        eprintln!("réglages : bulle caméra : {reason}");
    }
}

fn save(settings: &SettingsService) -> Result<(), String> {
    settings.save_appearance().map_err(save_failed)
}

pub(super) fn save_failed(error: std::io::Error) -> String {
    eprintln!("réglages : écriture impossible : {error}");
    SAVE_FAILED_MESSAGE.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_settings_window_may_change_a_setting() {
        assert_eq!(check_allowed(false, false), Err(NOT_ALLOWED.to_string()));
        assert_eq!(check_allowed(true, false), Ok(()));
    }

    #[test]
    fn a_recording_in_progress_refuses_every_setting() {
        assert_eq!(
            check_allowed(true, true),
            Err(RECORDING_MESSAGE.to_string())
        );
    }

    #[test]
    fn the_bar_changes_the_color_even_while_recording() {
        assert_eq!(check_color_change_allowed(BAR_LABEL, true), Ok(()));
        assert_eq!(check_color_change_allowed(SETTINGS_LABEL, false), Ok(()));
        assert_eq!(
            check_color_change_allowed(SETTINGS_LABEL, true),
            Err(RECORDING_MESSAGE.to_string())
        );
        assert_eq!(
            check_color_change_allowed("countdown", false),
            Err(NOT_ALLOWED.to_string())
        );
    }

    #[test]
    fn only_the_bar_and_the_settings_read_the_annotation_color() {
        assert!(may_read_annotation_color(BAR_LABEL));
        assert!(may_read_annotation_color(SETTINGS_LABEL));
        assert!(!may_read_annotation_color("panel"));
        let view = annotation_color_of(PaletteColor::Rouge);
        assert_eq!(view.current, "rouge");
        assert_eq!(view.palette.len(), PaletteColor::ALL.len());
    }

    #[test]
    fn view_is_sent_to_the_page_with_the_file_names() {
        let view = AppearanceView {
            appearance: Appearance::tutorial(),
            palette: palette_entries(),
            border_palette: BorderColor::entries(),
        };
        let json = serde_json::to_string(&view).unwrap();
        assert!(json.starts_with(
            r##"{"appearance":{"ring":{"color":"violet","size":56,"thickness":4,"opacity":100},"clicks":{"left_color":"violet","right_color":"ambre","size":76,"duration_ms":600},"keys":{"position":"bottom_center","text_size":26,"duration_ms":2000},"spotlight":{"radius":160,"darkness":60},"zoom":{"start_tenths":20},"annotations":{"color":"rouge","thickness":4,"shape":"free","clear_after_secs":0},"camera":{"shape":"round","portrait_ratio":"3_4","shadow":false,"border_width":3,"border_color":"graphite","corner_percent":44,"stick_to_edge":false}},"palette":[{"id":"violet","label":"Violet","hex":"#b85df1"}"##
        ));
        assert!(json.contains(r##""border_palette":[{"id":"graphite","label":"Graphite","hex":"#111114"},{"id":"violet""##));
    }
}
