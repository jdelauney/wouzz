// Export d'une vidéo selon un profil (US-039) : un second MP4 à côté de l'original, encodé par le
// `ffmpeg` installé sur le PC, ou téléchargé une fois avec l'accord du créateur (US-039), lancé comme programme séparé. L'original n'est jamais ouvert en écriture.

pub mod export_jobs;

pub mod domain {
    pub mod export_choice;
    pub mod export_name;
    pub mod export_profile;
    pub mod export_profile_book;
    pub mod ffmpeg_arguments;
    pub mod profile_settings;
    pub mod weight_limit;
}

pub mod infrastructure {
    mod encode_run;
    pub mod export_commands;
    pub mod export_error;
    pub mod export_profile_commands;
    pub mod export_profiles_store;
    pub mod export_tool_window;
    pub mod export_video;
    pub mod export_window;
    pub mod ffmpeg_archive;
    pub mod ffmpeg_download;
    pub mod ffmpeg_locator;
    pub mod ffmpeg_process;
    mod limit_check;
    mod limited_export;
    mod output_check;
    pub mod pass_logs;
    mod retried_removal;
}
