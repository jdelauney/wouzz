// Point d'entrée du cœur de Wouzz : assemble les plugins, le calque d'effets et les commandes Tauri.
// Les fonctionnalités (icône, capture, son, transcription…) s'ajoutent ici au fil des user stories.

pub mod features {
    pub mod camera;
    pub mod captions;
    pub mod export;
    pub mod input;
    pub mod overlay;
    pub mod prompter;
    pub mod recording;
    pub mod settings;
    pub mod tray;
    pub mod updates;
    pub mod zoom;
}

mod startup;

use features::camera::CameraBubble;
use features::camera::bubble_tracking::BubbleTracking;
use features::camera::infrastructure::bubble_commands::{
    bubble_look, camera_bubble_size, report_camera_choice_missing, report_camera_problem,
    resize_camera_bubble, set_camera_bubble_size,
};
use features::camera::infrastructure::bubble_window::BubbleWindow;
use features::camera::infrastructure::camera_warning_window::{
    CameraWarningWindow, camera_warning_problem, close_camera_warning, open_camera_settings,
};
use features::captions::editing_session::CaptionOriginStore;
use features::captions::infrastructure::caption_origin_store::FileCaptionOriginStore;
use features::captions::infrastructure::captions_editor_window::{
    CaptionsEditorWindow, captions_editor_state, close_captions_editor, open_captions_editor,
    replace_in_captions, revert_captions_to_origin, save_captions,
};
use features::captions::infrastructure::captions_prompt_window::{
    CaptionsPromptWindow, answer_captions_prompt, captions_prompt_state,
};
use features::captions::infrastructure::model_download::ModelDownloader;
use features::captions::infrastructure::model_window::{
    CaptionModelWindow, cancel_caption_model, caption_model_state, start_caption_model_download,
};
use features::captions::infrastructure::subtitled_files::clean_leftover_parts;
use features::captions::{CaptionOption, CaptionService};
use features::export::export_jobs::ExportJobs;
use features::export::infrastructure::export_commands::{
    cancel_export, cancel_export_and_close, export_finished_video, open_exported_video,
};
use features::export::infrastructure::export_profile_commands::{
    delete_export_profile, rename_export_profile, save_export_profile, update_export_profile,
};
use features::export::infrastructure::export_profiles_store::ExportProfilesStore;
use features::export::infrastructure::export_tool_window::{
    open_export_tool_sources, start_export_tool_download,
};
use features::export::infrastructure::export_video::clean_leftover_exports_in_background;
use features::export::infrastructure::export_window::{
    ExportChoiceWindow, answer_export_choice, export_choice_state,
};
use features::export::infrastructure::ffmpeg_download::clean_leftover_download_in_background;
use features::input::infrastructure::focus_watcher::UiaFocusWatcher;
use features::input::infrastructure::hotkey::GlobalHotkeys;
use features::input::infrastructure::keyboard_hook::KeyboardHook;
use features::input::infrastructure::mouse_hook::MouseHook;
use features::overlay::EffectsState;
use features::overlay::infrastructure::overlay_window::OverlayWindow;
use features::prompter::infrastructure::prompter_commands::{
    close_prompter, open_prompter, prompter_document, prompter_preferences, save_prompter_document,
    save_prompter_preferences, toggle_prompter_fullscreen,
};
use features::prompter::infrastructure::prompter_preferences_store::FilePrompterPreferencesStore;
use features::prompter::infrastructure::prompter_store::FilePrompterStore;
use features::prompter::infrastructure::prompter_window::PrompterWindow;
use features::recording::infrastructure::capture_protection::warn_if_lifted;
use features::recording::infrastructure::control_windows::{ControlWindows, window_ready};
use features::recording::infrastructure::disk_space::{VolumeDiskSpace, configured_limits};
use features::recording::infrastructure::finish_commands::{
    cancel_captions, cancel_subtitled_video, close_finish, create_subtitled_video, finish_captions,
    finish_video, fit_finish_window, open_finished_video, open_subtitled_video, open_videos_folder,
    rename_finished_video, reveal_finished_video,
};
use features::recording::infrastructure::finish_window::FinishWindows;
use features::recording::infrastructure::mic_warning_window::{
    MicWarningWindow, answer_mic_warning, mic_warning_kind, open_microphone_settings,
};
use features::recording::infrastructure::microphone_probe::WasapiProbe;
use features::recording::infrastructure::screen_watch::ScreenWatch;
use features::recording::infrastructure::toast_notifier::ToastNotifier;
use features::recording::{
    DiskGuard, FolderSource, MicrophoneChoice, MicrophoneGate, MicrophoneOption, Notice, Notifier,
    RecordingService, SharedRecording, SystemSoundOption,
};
use features::settings::SettingsService;
use features::settings::infrastructure::appearance_commands::{
    annotation_color_view, appearance_view, apply_setting, caption_style_view, commit_appearance,
    reset_section, save_caption_style, set_annotation_color,
};
use features::settings::infrastructure::choice_commands::{
    camera_choices, choose_camera, pick_video_folder, video_folder_view,
};
use features::settings::infrastructure::folder_picker::FolderPickerGate;
use features::settings::infrastructure::mic_check as mic;
use features::settings::infrastructure::onboarding_window::{
    finish_onboarding, onboarding_ready, quit_onboarding,
};
use features::settings::infrastructure::preset_commands::{
    choose_preset, delete_preset, presets_view, rename_preset, save_preset, update_preset,
};
use features::settings::infrastructure::settings_window::{
    SettingsWindow, close_settings, settings_state,
};
use features::settings::infrastructure::shortcut_commands::{
    assign_shortcut, begin_shortcut_capture, end_shortcut_capture, restore_shortcut,
    shortcut_label, shortcuts_view,
};
use features::settings::preset_live::LiveSettings;
use features::settings::preset_service::PresetService;
use features::tray::{
    MenuCaptureGuard, PanelWindow, StartupStatus, close_panel, panel_action,
    panel_choose_microphone, panel_choose_preset, panel_resize, panel_snapshot, quit_from_panel,
};
use features::updates::infrastructure::update_commands::{
    available_update, check_at_launch, check_for_updates, choose_startup_check, open_update_page,
    startup_check_choice, update_state,
};
use features::zoom::LiveZoomState;
use features::zoom::infrastructure::magnifier::Magnifier;
use startup::{start_hotkey, start_inputs_and_overlay, start_menu_protection};
use std::sync::Arc;
use std::time::Duration;

use tauri::Manager;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

/// Délai maximal laissé à la finalisation d'une vidéo quand Wouzz se ferme sans passer par le menu.
const EXIT_FINISH_LIMIT: Duration = Duration::from_secs(10);

/// Un seul Wouzz à la fois : deux anneaux décalés rendraient la vidéo illisible.
/// Le mutex nommé reste tenu jusqu'à la fin du processus (sa poignée n'est jamais fermée).
fn is_first_instance() -> bool {
    // SAFETY : appel Win32 sans pointeur à garder ; le nom est une chaîne statique valide.
    let created = unsafe { CreateMutexW(None, false, w!("Local\\Wouzz.SingleInstance")) };
    // SAFETY : lecture du dernier code d'erreur du fil courant, juste après l'appel.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // Mutex impossible à créer : mieux vaut démarrer que rester muet, on se croit seul.
    created.is_err() || !already_exists
}

/// Efface, sur un fil à part, les origines des sous-titres dont la vidéo n'existe plus : le lancement
/// n'attend pas le disque.
fn clean_origins_in_background(store: FileCaptionOriginStore) {
    let spawned = std::thread::Builder::new()
        .name("nettoyage-origines-sous-titres".to_string())
        .spawn(move || store.clean_orphans());
    if let Err(error) = spawned {
        eprintln!("nettoyage des origines des sous-titres impossible : {error}");
    }
}

/// L'enregistrement : sa session (avec la surveillance du disque) et ses fenêtres de contrôle.
fn manage_recording(app: &tauri::App, notifier: &Arc<dyn Notifier>, bubble: BubbleTracking) {
    let guard = DiskGuard::new(
        Arc::new(VolumeDiskSpace),
        Arc::clone(notifier),
        configured_limits(),
    );
    let windows = ControlWindows::new(app.handle().clone());
    // L'état du zoom est posé par `start_inputs_and_overlay`, avant ceci.
    let zoom = app.state::<LiveZoomState>().inner().clone();
    // Décochée à chaque lancement ; le menu de l'icône la change, l'enregistreur la lit au démarrage.
    let system_sound = SystemSoundOption::default();
    app.manage(system_sound.clone());
    // Le micro choisi se retrouve d'un lancement à l'autre (réglages, lus avant ceci) ; la liste des
    // micros branchés est déposée plus tard par le panneau, sur un fil à part.
    let saved_microphone = app.state::<SettingsService>().microphone();
    let microphone =
        MicrophoneOption::with_choice(MicrophoneChoice::from_setting(saved_microphone));
    app.manage(microphone.clone());
    // La case « Sous-titres » garde son état d'un lancement à l'autre (réglages, lus avant ceci) ;
    // elle ne reste cochée que si le modèle est encore là (effacé : la première coche le redemande).
    let model_window =
        CaptionModelWindow::new(windows.clone(), Arc::new(ModelDownloader::for_app()));
    let was_enabled = app.state::<SettingsService>().captions_enabled();
    let captions_option = CaptionOption::new(was_enabled && model_window.is_model_present());
    app.manage(model_window);
    app.manage(captions_option.clone());
    let captions = CaptionService::for_app(captions_option);
    // Une copie de voix laissée par un arrêt brutal ne reste pas sur le disque.
    captions.clean_leftover_copies();
    // Et dans le dossier choisi dans les Réglages, s'il y en a un (le dossier habituel est déjà nettoyé).
    // Sur un fil à part : un lecteur réseau injoignable ne doit pas geler le lancement.
    if let Some(folder) = app.state::<SettingsService>().video_folder() {
        let spawned = std::thread::Builder::new()
            .name("nettoyage-dossier-videos".to_string())
            .spawn(move || clean_leftover_parts(&folder));
        if let Err(error) = spawned {
            eprintln!("nettoyage du dossier des vidéos impossible : {error}");
        }
    }
    // Les exports interrompus (Wouzz quitté) ne laissent pas de fichier de travail.
    clean_leftover_exports_in_background(app.state::<SettingsService>().video_folder());
    clean_leftover_download_in_background();
    app.manage(ExportJobs::default());
    app.manage(ExportProfilesStore::in_app_data());
    app.manage(ExportChoiceWindow::new(windows.clone()));
    // La fenêtre de fin génère elle-même les sous-titres d'une vidéo qui n'en a pas (US-013).
    let caption_service = captions.clone();
    app.manage(CaptionsPromptWindow::new(windows.clone()));
    // Une seule transcription de départ par vidéo : l'éditeur et les fenêtres de fin la partagent.
    let origin_store = FileCaptionOriginStore::for_app();
    clean_origins_in_background(origin_store.clone());
    let origin: Arc<dyn CaptionOriginStore> = Arc::new(origin_store);
    app.manage(CaptionsEditorWindow::new(
        windows.clone(),
        Arc::clone(&origin),
    ));
    let shared = SharedRecording::for_screen(
        guard,
        zoom,
        system_sound,
        microphone.clone(),
        captions,
        bubble,
    );
    // Avant le compte à rebours, un micro absent ou refusé par Windows s'annonce dans la fenêtre « mic-warning ».
    let warning = MicWarningWindow::new(windows.clone());
    let gate = MicrophoneGate::new(
        Arc::new(WasapiProbe::new(microphone.clone())),
        Arc::new(warning.clone()),
    );
    // À l'arrêt, la fenêtre de fin s'ouvre : le service passe par `FinishWindows`, qui enveloppe les
    // fenêtres de contrôle. La commande `window_ready` les lit dans l'état de l'app ; le service en tient une copie.
    let finish = FinishWindows::new(windows.clone(), caption_service, origin);
    // Le dossier des vidéos choisi dans les Réglages est relu à chaque démarrage d'un enregistrement.
    let handle = app.handle().clone();
    let folder_source: FolderSource =
        Arc::new(move || handle.state::<SettingsService>().video_folder());
    app.manage(
        RecordingService::new(shared, Arc::new(finish.clone()), Arc::clone(notifier))
            .with_microphone_gate(Arc::new(gate))
            .with_folder_source(folder_source),
    );
    app.manage(windows);
    // Sert au démarrage depuis le menu de l'icône : l'écran où le curseur s'est posé en dernier.
    app.manage(ScreenWatch::start());
    app.manage(finish);
    app.manage(warning);
}

/// Démarre les écoutes, le calque et l'icône. Un échec n'arrête pas Wouzz : l'icône prévient le créateur.
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    warn_if_lifted();
    // Les réglages d'abord : le préréglage actif (« Tutoriel » si le fichier manque ou est abîmé)
    // donne les interrupteurs de chaque effet. L'effet général démarre toujours coupé (voir plus bas).
    let settings = SettingsService::load_from_app_data();
    // Les préréglages du créateur : à part des réglages, une entrée abîmée est écartée seule. Le préréglage
    // actif qui n'existe plus redonne « Tutoriel » ; ses interrupteurs sont posés dès le lancement
    // (la bulle caméra, le son du PC et les sous-titres gardent leur règle de lancement).
    let presets = PresetService::load_from_app_data();
    let active = presets.settle_active(&settings);
    // Les effets démarrent toujours coupés, accueil terminé ou non : le créateur les allume lui-même
    // (icône, panneau, raccourci). Ce choix n'est pas gardé dans `settings.json`.
    let effects = EffectsState::at_launch(false, &settings.builtin_preset());
    LiveSettings::apply_effect_switches(&effects, &active.effects);
    let damaged_settings = settings.take_damage_to_report();
    app.manage(settings);
    let discarded_presets = presets.take_discard_to_report();
    app.manage(presets);
    let started = start_inputs_and_overlay(app, &effects);
    app.manage(effects);
    let notifier: Arc<dyn Notifier> = Arc::new(ToastNotifier::new(app.handle().clone()));
    // Une seule fois, après le démarrage : le fichier abîmé a déjà été remplacé par les valeurs du « Tutoriel ».
    if damaged_settings {
        notifier.notify(Notice::SettingsDamaged);
    }
    if discarded_presets {
        notifier.notify(Notice::PresetsDiscarded);
    }
    // La place de la bulle et les traces de ses déplacements : la bulle les écrit, l'enregistreur et
    // la fenêtre de fin les lisent.
    let bubble = BubbleTracking::default();
    app.manage(bubble.clone());
    manage_recording(app, &notifier, bubble.clone());
    // Le message d'erreur de la webcam est une fenêtre de contrôle : protégée de la capture.
    let controls = app.state::<ControlWindows>().inner().clone();
    let warning = CameraWarningWindow::new(controls.clone());
    // Le panneau de l'icône (clic gauche) : fenêtre de contrôle, protégée de la capture.
    // Les Réglages des effets : autre fenêtre de contrôle, ouverte depuis le panneau et le menu de secours.
    app.manage(SettingsWindow::new(controls.clone()));
    // Le prompteur : fenêtre de contrôle aussi, ouverte depuis le panneau ; son texte est gardé à part.
    app.manage(FilePrompterStore::in_app_data());
    app.manage(FilePrompterPreferencesStore::in_app_data());
    app.manage(PrompterWindow::new(controls.clone(), Arc::clone(&notifier)));
    // Une seule boîte « Choisir un dossier » à la fois.
    app.manage(FolderPickerGate::default());
    app.manage(PanelWindow::new(controls));
    app.manage(warning.clone());
    // Éteinte à chaque lancement : le menu de l'icône (créé plus bas) l'allume.
    let effects = app.state::<EffectsState>().inner().clone();
    let camera = CameraBubble::new(
        BubbleWindow::new(app.handle().clone(), bubble.spot),
        effects,
        warning,
    );
    // Pendant le zoom en direct, la bulle se réduit pour garder à l'écran sa taille et sa place normales.
    camera.follow_zoom(app.state::<LiveZoomState>().watch());
    app.manage(camera);
    // La vérification des mises à jour part avant que le panneau puisse s'ouvrir : son service est là.
    check_at_launch(app.handle());
    start_menu_protection(app);
    let hotkey = start_hotkey(app, notifier.as_ref());
    // L'accueil (premier lancement) montre l'icône à « Terminer » ; sinon elle est là tout de suite.
    features::settings::infrastructure::onboarding_window::launch(
        app,
        StartupStatus { hotkey, ..started },
    )?;
    Ok(())
}

/// Quelle que soit la façon de quitter, la vidéo en cours est finalisée et gardée, et le calque
/// (donc l'anneau) est encore là jusqu'à la dernière image. Ceci tourne sur le fil principal : un
/// démarrage en cours peut attendre ce fil pour créer ses fenêtres tout en tenant le verrou de la
/// session ; l'attente est donc bornée, au lieu de bloquer Wouzz pour toujours.
fn finish_recording_on_exit(app: &tauri::AppHandle) {
    let Some(service) = app.try_state::<RecordingService>() else {
        return;
    };
    match service.finish_within(EXIT_FINISH_LIMIT) {
        Some(Err(error)) => eprintln!("arrêt de l'enregistrement à la sortie : {error:?}"),
        None => eprintln!("arrêt de l'enregistrement à la sortie : délai dépassé"),
        Some(Ok(())) => {}
    }
}

/// Tauri quitte par `std::process::exit` : `Drop` ne tourne pas, on arrête les hooks puis le calque ici.
fn stop_features(app: &tauri::AppHandle) {
    // Le raccourci d'abord : plus aucune prise ne peut démarrer pendant la finalisation.
    if let Some(hotkey) = app.try_state::<GlobalHotkeys>() {
        hotkey.stop();
    }
    // La bulle se ferme (sa place est gardée tout de suite, la webcam relâchée) avant la finalisation.
    if let Some(camera) = app.try_state::<CameraBubble>() {
        camera.close();
    }
    // L'écran revient à la normale avant la finalisation, qui peut durer.
    if let Some(magnifier) = app.try_state::<Magnifier>() {
        magnifier.stop();
    }
    // Sortie par un autre chemin que « Quitter » : au moins la place du prompteur est écrite.
    if let Some(prompter) = app.try_state::<PrompterWindow>() {
        prompter.keep_geometry_now();
    }
    finish_recording_on_exit(app);
    if let Some(hook) = app.try_state::<MouseHook>() {
        hook.stop();
    }
    if let Some(hook) = app.try_state::<KeyboardHook>() {
        hook.stop();
    }
    if let Some(watcher) = app.try_state::<UiaFocusWatcher>() {
        watcher.stop();
    }
    if let Some(overlay) = app.try_state::<OverlayWindow>() {
        overlay.stop();
    }
    if let Some(guard) = app.try_state::<MenuCaptureGuard>() {
        guard.remove();
    }
}

/// « Arrêter » de la barre d'enregistrement. En Tauri 2, les commandes de l'app restent ouvertes à
/// toutes les fenêtres tant que `app_manifest` n'est pas déclaré : les capabilities ne limitent pas
/// celle-ci. Elle ne risque rien : sans enregistrement en cours, elle ne fait rien, et Wouzz ne
/// charge que ses propres pages.
#[tauri::command]
fn stop_recording(app: tauri::AppHandle) {
    features::tray::stop_recording_from_bar(&app);
}

/// « Pause » de la barre : sans enregistrement en cours, elle ne fait rien (même garantie que « Arrêter »).
#[tauri::command]
fn pause_recording(app: tauri::AppHandle) {
    features::tray::pause_recording_from_bar(&app);
}

/// « Reprendre » de la barre : sans pause en cours, elle ne fait rien.
#[tauri::command]
fn resume_recording(app: tauri::AppHandle) {
    features::tray::resume_recording_from_bar(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !is_first_instance() {
        return;
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            window_ready,
            stop_recording,
            pause_recording,
            resume_recording,
            finish_video,
            finish_captions,
            cancel_captions,
            create_subtitled_video,
            cancel_subtitled_video,
            open_subtitled_video,
            export_finished_video,
            cancel_export,
            open_exported_video,
            cancel_export_and_close,
            export_choice_state,
            answer_export_choice,
            save_export_profile,
            update_export_profile,
            rename_export_profile,
            delete_export_profile,
            start_export_tool_download,
            open_export_tool_sources,
            open_finished_video,
            rename_finished_video,
            reveal_finished_video,
            open_videos_folder,
            close_finish,
            fit_finish_window,
            mic_warning_kind,
            answer_mic_warning,
            open_microphone_settings,
            caption_model_state,
            start_caption_model_download,
            cancel_caption_model,
            captions_prompt_state,
            answer_captions_prompt,
            open_captions_editor,
            captions_editor_state,
            save_captions,
            replace_in_captions,
            revert_captions_to_origin,
            close_captions_editor,
            onboarding_ready,
            finish_onboarding,
            quit_onboarding,
            mic::start_mic_check,
            mic::stop_mic_check,
            mic::open_mic_settings,
            resize_camera_bubble,
            camera_bubble_size,
            set_camera_bubble_size,
            report_camera_problem,
            camera_warning_problem,
            close_camera_warning,
            open_camera_settings,
            close_panel,
            quit_from_panel,
            panel_snapshot,
            panel_action,
            panel_choose_microphone,
            panel_resize,
            settings_state,
            close_settings,
            open_prompter,
            prompter_document,
            save_prompter_document,
            prompter_preferences,
            save_prompter_preferences,
            toggle_prompter_fullscreen,
            close_prompter,
            appearance_view,
            annotation_color_view,
            set_annotation_color,
            apply_setting,
            caption_style_view,
            save_caption_style,
            presets_view,
            save_preset,
            choose_preset,
            update_preset,
            rename_preset,
            delete_preset,
            shortcuts_view,
            shortcut_label,
            begin_shortcut_capture,
            end_shortcut_capture,
            assign_shortcut,
            restore_shortcut,
            panel_choose_preset,
            commit_appearance,
            reset_section,
            camera_choices,
            choose_camera,
            video_folder_view,
            pick_video_folder,
            bubble_look,
            report_camera_choice_missing,
            available_update,
            open_update_page,
            update_state,
            check_for_updates,
            startup_check_choice,
            choose_startup_check
        ])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("échec du démarrage de Wouzz");
    app.run(|app, event| {
        match event {
            // Wouzz vit dans la zone de notification, sans fenêtre : fermer la dernière fenêtre de
            // contrôle (fin du compte à rebours ou de la barre) ne doit pas le quitter. Seul
            // « Quitter Wouzz » (code d'arrêt donné) le fait.
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            tauri::RunEvent::Exit => stop_features(app),
            // Une capture de raccourci jamais close : les raccourcis reviennent quand les Réglages perdent le focus ou se ferment.
            tauri::RunEvent::WindowEvent { label, event, .. } => {
                features::settings::infrastructure::shortcut_commands::on_window_event(
                    app, &label, &event,
                );
                features::export::infrastructure::export_commands::on_window_event(
                    app, &label, &event,
                );
            }
            _ => {}
        }
    });
}
