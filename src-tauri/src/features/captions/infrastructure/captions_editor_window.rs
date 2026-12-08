// La fenêtre « captions-editor » (US-033) : depuis la fenêtre de fin, le créateur relit les sous-titres
// de sa vidéo, corrige le texte des phrases et les enregistre dans le `.srt`. Son contenu est en React
// (`src/app/captions-editor/`) ; ce fichier la crée, la protège de la capture et porte ses commandes.
// La page n'envoie jamais de chemin, seulement les textes, que le cœur revérifie.
// Protégée AVANT d'être montrée (`ControlWindows::open_hidden`) ; Alt + F4 ne la ferme pas : la page décide.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tauri::{Emitter, Manager, State, WindowEvent};

use crate::features::captions::domain::caption_edit::PhraseProblem;
use crate::features::captions::editing_session::{
    BeginError, Begun, CaptionOriginStore, CaptionsEditing, EditorView, PhraseView, ReplaceResult,
    RevertResult, SaveResult,
};
use crate::features::recording::infrastructure::control_windows::{
    Anchor, ControlWindows, WindowSpec,
};
use crate::features::recording::infrastructure::finish_window::FinishWindows;
use crate::features::recording::infrastructure::system_context;

pub const CAPTIONS_EDITOR_LABEL: &str = "captions-editor";
/// Événement envoyé à la page quand la fenêtre est fermée par un autre moyen que ses boutons.
const EVENT_CLOSE_REQUESTED: &str = "captions-editor-close-requested";

const NOT_THE_EDITOR: &str =
    "Cette fenêtre n'est pas l'éditeur des sous-titres. Fermez cette fenêtre.";
const NOT_A_VIDEO: &str = "Cette fenêtre ne correspond pas à une vidéo. Fermez cette fenêtre.";
const UNREADABLE: &str = "Les sous-titres de cette vidéo n'ont pas pu être lus. Vérifiez le fichier .srt à côté de la vidéo.";
const OTHER_VIDEO_OPEN: &str =
    "L'éditeur des sous-titres est déjà ouvert pour une autre vidéo. Fermez-le d'abord.";
const OPEN_FAILED: &str = "L'éditeur des sous-titres n'a pas pu s'ouvrir. Réessayez.";
const OUT_OF_SYNC: &str =
    "Les sous-titres affichés ne correspondent plus au fichier. Fermez l'éditeur, puis rouvrez-le.";

// Une fenêtre à part : le lecteur de la vidéo en haut, la liste des phrases dessous.
const CAPTIONS_EDITOR_WINDOW: WindowSpec = WindowSpec {
    label: Cow::Borrowed(CAPTIONS_EDITOR_LABEL),
    width: 720.0,
    height: 680.0,
    anchor: Anchor::Center,
    is_interactive: true,
};

/// Adaptateur Tauri de l'éditeur. Une copie est gérée par Tauri : les commandes de la fenêtre y
/// trouvent la correction en cours.
#[derive(Clone)]
pub struct CaptionsEditorWindow {
    controls: ControlWindows,
    editing: CaptionsEditing,
}

impl CaptionsEditorWindow {
    pub fn new(controls: ControlWindows, origin: Arc<dyn CaptionOriginStore>) -> Self {
        Self {
            controls,
            editing: CaptionsEditing::new(origin),
        }
    }

    /// Crée la fenêtre protégée et la montre une fois sa page chargée. Bloque : hors du fil principal.
    fn open_window(&self) -> Result<(), String> {
        let monitor = system_context::screen_under_cursor()
            .and_then(|screen| self.controls.target_monitor(screen))
            .or_else(|| self.controls.app.primary_monitor().ok().flatten())
            .ok_or("aucun écran trouvé pour l'éditeur des sous-titres")?;
        let window = self
            .controls
            .open_hidden(&CAPTIONS_EDITOR_WINDOW, &monitor)?;
        let this = self.clone();
        window.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = this
                    .controls
                    .app
                    .emit_to(CAPTIONS_EDITOR_LABEL, EVENT_CLOSE_REQUESTED, ());
            }
            WindowEvent::Destroyed => this.editing.end(),
            _ => {}
        });
        self.controls
            .show_when_ready(&window, CAPTIONS_EDITOR_LABEL)?;
        window
            .set_focus()
            .map_err(|error| format!("focus de l'éditeur des sous-titres : {error}"))
    }

    /// Ouvre la portée du protocole `asset` pour ce seul fichier : le lecteur de l'éditeur ne peut lire
    /// aucune autre vidéo. Tauri 2.13 ne sait pas retirer un fichier de la portée (`forbid_file` est
    /// définitif et l'emporterait aussi à la réouverture de la même vidéo) : le fichier reste donc
    /// permis jusqu'à la fin du programme, et la portée ne contient jamais que des vidéos corrigées.
    /// Un échec n'empêche pas de corriger le texte : le lecteur affichera son message.
    fn allow_video(&self, video: &Path) {
        if let Err(error) = self.controls.app.asset_protocol_scope().allow_file(video) {
            eprintln!("éditeur des sous-titres : lecteur sans accès à la vidéo : {error}");
        }
    }

    fn bring_to_front(&self) {
        if let Some(window) = self.controls.app.get_webview_window(CAPTIONS_EDITOR_LABEL) {
            let _ = window.set_focus();
        }
    }
}

/// La vidéo telle que la fenêtre de fin la voit (renommée depuis l'ouverture ?) ; `None` sans éditeur ouvert.
fn video_now_of(editor: &CaptionsEditorWindow, finish: &FinishWindows) -> Option<PathBuf> {
    let id = editor.editing.open_finish_id()?;
    finish.current_video(id)
}

/// Seul l'éditeur peut appeler ses commandes ; son nom vient de Tauri.
fn is_editor(window: &tauri::Window) -> bool {
    window.label() == CAPTIONS_EDITOR_LABEL
}

/// « Corriger les sous-titres » de la fenêtre de fin : lit le `.srt` de la vidéo de cette fenêtre,
/// puis ouvre l'éditeur. Échoue avec un message pour le créateur (`.srt` illisible, éditeur déjà
/// ouvert pour une autre vidéo).
#[tauri::command]
pub async fn open_captions_editor(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    editor: State<'_, CaptionsEditorWindow>,
) -> Result<(), String> {
    let (id, video) = finish
        .video_of_window(window.label())
        .ok_or_else(|| NOT_A_VIDEO.to_string())?;
    match editor.editing.begin(id, video.clone()) {
        Ok(Begun::Started) => editor.allow_video(&video),
        Ok(Begun::AlreadyOpen) => {
            editor.bring_to_front();
            return Ok(());
        }
        Err(BeginError::Unreadable) => return Err(UNREADABLE.to_string()),
        Err(BeginError::OtherVideoOpen) => return Err(OTHER_VIDEO_OPEN.to_string()),
    }
    let this = (*editor).clone();
    let opened = tauri::async_runtime::spawn_blocking(move || {
        let result = this.open_window();
        if result.is_err() {
            this.editing.end();
        }
        result
    })
    .await;
    match opened {
        Ok(Ok(())) => Ok(()),
        Ok(Err(reason)) => {
            eprintln!("éditeur des sous-titres : {reason}");
            Err(OPEN_FAILED.to_string())
        }
        Err(_) => Err(OPEN_FAILED.to_string()),
    }
}

/// Les phrases à afficher ; `None` hors de l'éditeur ou sans correction en cours.
#[tauri::command]
pub async fn captions_editor_state(
    window: tauri::Window,
    editor: State<'_, CaptionsEditorWindow>,
) -> Result<Option<EditorView>, String> {
    Ok(if is_editor(&window) {
        editor.editing.view()
    } else {
        None
    })
}

/// Un texte refusé, tel que la page le reçoit : le rang de la phrase et la raison (mot d'une liste fermée).
#[derive(Serialize)]
pub struct ProblemView {
    index: usize,
    reason: &'static str,
}

/// Ce que donne « Enregistrer » : jamais de détail technique, seulement l'issue.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum SaveOutcome {
    /// Écrit ; les phrases qui restent (les phrases vidées sont retirées).
    Saved { phrases: Vec<PhraseView> },
    /// Des textes ne respectent pas les règles ; rien n'est écrit.
    Invalid { problems: Vec<ProblemView> },
    /// Le `.srt` n'a pas pu être remplacé (ouvert ailleurs, disque plein) : il est intact.
    WriteFailed,
}

fn problem_view(problem: PhraseProblem) -> ProblemView {
    ProblemView {
        index: problem.index,
        reason: problem.problem.code(),
    }
}

/// « Enregistrer » : le cœur valide les textes (un par phrase, dans l'ordre), puis remplace le `.srt`
/// de la vidéo de la fenêtre de fin d'où vient l'éditeur.
#[tauri::command]
pub async fn save_captions(
    window: tauri::Window,
    texts: Vec<String>,
    finish: State<'_, FinishWindows>,
    editor: State<'_, CaptionsEditorWindow>,
) -> Result<SaveOutcome, String> {
    if !is_editor(&window) {
        return Err(NOT_THE_EDITOR.to_string());
    }
    let video_now = video_now_of(&editor, &finish);
    match editor.editing.save(&texts, video_now) {
        SaveResult::Saved(phrases) => Ok(SaveOutcome::Saved { phrases }),
        SaveResult::Invalid(problems) => Ok(SaveOutcome::Invalid {
            problems: problems.into_iter().map(problem_view).collect(),
        }),
        SaveResult::WriteFailed => Ok(SaveOutcome::WriteFailed),
        SaveResult::Refused => Err(OUT_OF_SYNC.to_string()),
    }
}

/// Ce que donne « Remplacer » : jamais de détail technique, seulement l'issue.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum ReplaceOutcome {
    /// Textes à afficher, phrases corrigées, rang des phrases laissées (trop longues). Rien n'est écrit.
    Replaced {
        texts: Vec<String>,
        replaced: usize,
        skipped: Vec<usize>,
    },
    NothingFound,
    /// Le texte cherché ou de remplacement ne convient pas (mot d'une liste fermée).
    Rejected {
        reason: &'static str,
    },
}

/// « Remplacer » : le cœur change le texte exact (sensible à la casse) dans les textes affichés, un par phrase.
#[tauri::command]
pub async fn replace_in_captions(
    window: tauri::Window,
    texts: Vec<String>,
    search: String,
    replacement: String,
    editor: State<'_, CaptionsEditorWindow>,
) -> Result<ReplaceOutcome, String> {
    if !is_editor(&window) {
        return Err(NOT_THE_EDITOR.to_string());
    }
    match editor.editing.replace(&texts, &search, &replacement) {
        ReplaceResult::Done(done) => Ok(ReplaceOutcome::Replaced {
            texts: done.texts,
            replaced: done.replaced,
            skipped: done.skipped,
        }),
        ReplaceResult::NothingFound => Ok(ReplaceOutcome::NothingFound),
        ReplaceResult::Rejected(error) => Ok(ReplaceOutcome::Rejected {
            reason: error.code(),
        }),
        ReplaceResult::Refused => Err(OUT_OF_SYNC.to_string()),
    }
}

/// Ce que donne « Revenir au texte d'origine ».
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum RevertOutcome {
    /// Phrases de la transcription de départ ; rien n'est écrit avant « Enregistrer ».
    Reverted {
        phrases: Vec<PhraseView>,
    },
    OriginUnreadable,
}

/// « Revenir au texte d'origine » (confirmé par la page) : rend les phrases de la transcription de départ.
#[tauri::command]
pub async fn revert_captions_to_origin(
    window: tauri::Window,
    finish: State<'_, FinishWindows>,
    editor: State<'_, CaptionsEditorWindow>,
) -> Result<RevertOutcome, String> {
    if !is_editor(&window) {
        return Err(NOT_THE_EDITOR.to_string());
    }
    let video_now = video_now_of(&editor, &finish);
    match editor.editing.revert_to_origin(video_now) {
        RevertResult::Reverted(phrases) => Ok(RevertOutcome::Reverted { phrases }),
        RevertResult::OriginUnreadable => Ok(RevertOutcome::OriginUnreadable),
        RevertResult::Refused => Err(OUT_OF_SYNC.to_string()),
    }
}

/// « Fermer » (décidé par la page : rien à perdre, ou choix du créateur) : la fenêtre est détruite.
#[tauri::command]
pub async fn close_captions_editor(window: tauri::Window) {
    if is_editor(&window) {
        let _ = window.destroy();
    }
}
