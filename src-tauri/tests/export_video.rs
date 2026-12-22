// US-039 (@integration) : l'export d'une vidéo selon un profil, avec le vrai `ffmpeg` du PC. Les vidéos sont
// des mires et un son fabriqués par `ffmpeg` dans un dossier temporaire : aucune donnée réelle, aucun
// accès réseau. Sans `ffmpeg` utilisable (libx264 et aac), ces tests échouent en le disant.

mod common;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use common::TempFolder;
use wouzz_lib::features::export::domain::export_choice::{
    ChoiceRequest, ExportChoice, ExportSource,
};
use wouzz_lib::features::export::domain::export_profile::ExportProfile;
use wouzz_lib::features::export::domain::export_profile_book::PersonalProfile;
use wouzz_lib::features::export::domain::profile_settings::{Definition, ProfileSettings};
use wouzz_lib::features::export::infrastructure::export_profiles_store::ExportProfilesStore;
use wouzz_lib::features::export::infrastructure::export_video::{
    ExportControl, ExportError, clean_leftover_exports, export_video, source_file,
};
use wouzz_lib::features::export::infrastructure::ffmpeg_locator::FfmpegLocator;
use wouzz_lib::features::export::infrastructure::ffmpeg_process::{FfmpegProcess, drain_lines};

const NAME: &str = "TCD – épisode 1.mp4";

fn ffmpeg() -> PathBuf {
    FfmpegLocator::for_app().find(&AtomicBool::new(false)).expect(
        "FFmpeg introuvable : ces tests exigent un ffmpeg avec libx264 et aac, dans le PATH ou dans %LOCALAPPDATA%\\Wouzz\\ffmpeg",
    )
}

/// Une mire animée de `seconds` secondes, avec ou sans son.
fn make_video(path: &Path, size: &str, seconds: u32, has_sound: bool) {
    fs::create_dir_all(path.parent().expect("dossier")).expect("dossier de test");
    let mut command = Command::new(ffmpeg());
    command.args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"]);
    command.arg(format!("testsrc2=size={size}:rate=30:duration={seconds}"));
    if has_sound {
        command.args(["-f", "lavfi", "-i"]);
        command.arg(format!(
            "sine=frequency=440:sample_rate=48000:duration={seconds}"
        ));
        command.args(["-c:a", "aac"]);
    }
    command.args([
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-pix_fmt",
        "yuv444p",
    ]);
    let status = command.arg(path).status().expect("ffmpeg lancé");
    assert!(status.success(), "vidéo de test non fabriquée");
}

/// Ce que `ffmpeg -i` dit d'un fichier (durée et pistes).
fn describe(path: &Path) -> String {
    let output = Command::new(ffmpeg())
        .args(["-hide_banner", "-i"])
        .arg(path)
        .output()
        .expect("ffmpeg lancé");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// La ligne `Duration: …` sans le reste : deux fichiers synchrones ont la même, au dixième près.
fn duration_seconds(description: &str) -> f64 {
    let clock = description
        .split("Duration: ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .expect("durée annoncée");
    clock.split(':').fold(0.0, |total, part| {
        total * 60.0 + part.parse::<f64>().expect("nombre")
    })
}

/// Les fichiers du dossier, cachés ou non : un `.part` oublié se verrait ici.
fn file_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("dossier")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn export_with(video: &Path, profile: ExportProfile) -> Result<PathBuf, ExportError> {
    export_video(&ffmpeg(), video, &profile.recipe(), ExportControl::none())
}

fn export(video: &Path) -> Result<PathBuf, ExportError> {
    export_with(video, ExportProfile::YOUTUBE)
}

/// La taille `LxH` de l'image, telle que `ffmpeg` l'annonce.
fn frame_size(path: &Path) -> String {
    let description = describe(path);
    let video = description
        .lines()
        .find(|line| line.contains("Video:"))
        .expect("piste image");
    video
        .split([' ', ','])
        .find(|word| {
            word.split_once('x').is_some_and(|(width, height)| {
                width.parse::<u32>().is_ok() && height.parse::<u32>().is_ok()
            })
        })
        .expect("taille annoncée")
        .to_string()
}

/// Le son tel qu'il est dans le fichier, paquet par paquet : identique s'il a été recopié.
fn sound_fingerprint(path: &Path) -> Vec<u8> {
    let output = Command::new(ffmpeg())
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-map", "0:a:0", "-c", "copy", "-f", "md5", "-"])
        .output()
        .expect("ffmpeg lancé");
    assert!(output.status.success(), "son illisible");
    output.stdout
}

// US-039-1 – Export réussi : l'original n'a pas changé (profil « Léger »)
#[test]
fn us_039_1_export_leger_reussi_l_original_n_a_pas_change() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "640x480", 3, true);
    let original = fs::read(&video).expect("original lu");

    let exported = export_with(&video, ExportProfile::LIGHT).expect("export");

    assert_eq!(exported, folder.0.join("TCD – épisode 1 (Léger).mp4"));
    assert_eq!(fs::read(&video).expect("original relu"), original);
    assert_eq!(file_names(&folder.0), ["TCD – épisode 1 (Léger).mp4", NAME]);
    assert_eq!(frame_size(&exported), "640x480", "définition gardée");
}

// US-039-1 – Vidéo plus petite que 720p : elle n'est pas agrandie
#[test]
fn us_039_1_video_plus_petite_que_720p_elle_n_est_pas_agrandie() {
    let folder = TempFolder::new();
    for (size, expected) in [("640x480", "640x480"), ("321x241", "320x240")] {
        let video = folder.0.join(format!("Petite {size}.mp4"));
        make_video(&video, size, 1, true);

        for profile in [ExportProfile::COURSE, ExportProfile::SOCIAL] {
            let exported = export_with(&video, profile).expect("export");

            assert_eq!(frame_size(&exported), expected, "{size} {}", profile.id);
        }
    }
}

// US-039-1 – Les bornes suivent l'orientation : paysage, portrait et écran très large
#[test]
fn us_039_1_grande_video_reduite_sans_deformation_selon_son_orientation() {
    let folder = TempFolder::new();
    let cases = [
        ("1920x1080", ExportProfile::COURSE, "1280x720"),
        ("1080x1920", ExportProfile::COURSE, "720x1280"),
        ("2560x1440", ExportProfile::SOCIAL, "1920x1080"),
        ("1440x2560", ExportProfile::SOCIAL, "1080x1920"),
        ("3440x1440", ExportProfile::COURSE, "1280x536"),
    ];
    for (size, profile, expected) in cases {
        let video = folder.0.join(format!("Grande {size}.mp4"));
        make_video(&video, size, 1, false);

        let exported = export_with(&video, profile).expect("export");

        assert_eq!(frame_size(&exported), expected, "{size} {}", profile.id);
    }
}

// US-039-1 – Chaque profil donne son fichier ; hors « YouTube », le son est recopié tel quel
#[test]
fn us_039_1_chaque_profil_donne_son_fichier() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "640x360", 2, true);
    let sound = sound_fingerprint(&video);

    // « Taille maximale » ne s'exporte pas sans limite : ses tests sont dans `export_weight_limit.rs`.
    let profiles = ExportProfile::ALL
        .iter()
        .filter(|profile| **profile != ExportProfile::MAX_SIZE);
    for profile in profiles.clone() {
        let exported = export_with(&video, *profile).expect(profile.id);

        let name = format!("TCD – épisode 1 ({}).mp4", profile.label);
        assert_eq!(exported, folder.0.join(name));
        let description = describe(&exported);
        assert!(description.contains("yuv420p"), "{description}");
        if *profile != ExportProfile::YOUTUBE {
            assert_eq!(sound_fingerprint(&exported), sound, "{}", profile.id);
        }
    }
    let expected = profiles.count() + 1;
    assert_eq!(
        file_names(&folder.0).len(),
        expected,
        "aucun fichier de travail"
    );
}

// US-040-1 – Export avec un profil personnel : la vidéo porte son nom
#[test]
fn us_040_1_export_avec_un_profil_personnel_la_video_porte_son_nom() {
    let (folder, data) = (TempFolder::new(), TempFolder::new());
    let video = folder.0.join(NAME);
    make_video(&video, "1920x1080", 1, true);
    let store = ExportProfilesStore::new(data.0.clone());
    let settings = ProfileSettings {
        definition: Definition::Hd,
        ..ExportProfile::YOUTUBE.default_settings()
    };
    let (book, id) = store
        .add(PersonalProfile {
            name: "Formation interne".to_string(),
            base: "youtube".to_string(),
            settings,
        })
        .expect("enregistré");
    let request = ChoiceRequest {
        profile: id,
        source: "original".to_string(),
        settings: None,
    };
    let choice = ExportChoice::parse(&book, request, false).expect("choix");

    let exported =
        export_video(&ffmpeg(), &video, &choice.recipe, ExportControl::none()).expect("export");

    assert_eq!(
        exported,
        folder.0.join("TCD – épisode 1 (Formation interne).mp4")
    );
    assert_eq!(frame_size(&exported), "1280x720");
}

// US-039 – Version sous-titrée supprimée après l'ouverture du choix : un message, aucun export
#[test]
fn us_039_1_version_sous_titree_supprimee_apres_le_choix() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let original = folder.0.join(NAME);
    let subtitled = folder.0.join("TCD – épisode 1 (sous-titres).mp4");
    fs::write(&original, b"originale").expect("vidéo");
    fs::write(&subtitled, b"sous-titree").expect("version");
    let pick = |source| source_file(source, original.clone(), Some(subtitled.clone()));
    assert_eq!(pick(ExportSource::Subtitled), Ok(subtitled.clone()));
    assert_eq!(pick(ExportSource::Original), Ok(original.clone()));

    fs::remove_file(&subtitled).expect("supprimée depuis l'Explorateur");

    assert_eq!(
        pick(ExportSource::Subtitled),
        Err(ExportError::SubtitledNotFound)
    );
    assert_eq!(file_names(&folder.0), [NAME]);
}

// US-039-1 – Réglages du profil « YouTube », original inchangé
#[test]
fn us_039_1_export_youtube_suit_les_reglages_conseilles() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "321x241", 3, true);
    let original = fs::read(&video).expect("original lu");

    let exported = export(&video).expect("export");

    assert_eq!(exported, folder.0.join("TCD – épisode 1 (YouTube).mp4"));
    assert_eq!(fs::read(&video).expect("original relu"), original);
    assert_eq!(
        file_names(&folder.0),
        ["TCD – épisode 1 (YouTube).mp4", NAME],
        "aucun fichier de travail"
    );
    let description = describe(&exported);
    for expected in [
        "h264 (High)",
        "yuv420p",
        "320x240",
        "30 fps",
        "aac",
        "48000 Hz",
    ] {
        assert!(description.contains(expected), "{expected} : {description}");
    }
    let gap = duration_seconds(&description) - duration_seconds(&describe(&video));
    assert!(gap.abs() < 0.2, "durée gardée : {gap}");
}

// US-039-1 – Second export « YouTube » : le premier n'est pas écrasé
#[test]
fn us_039_1_second_export_youtube_le_premier_n_est_pas_ecrase() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "320x240", 1, true);
    let first = export(&video).expect("premier export");
    let first_bytes = fs::read(&first).expect("premier lu");

    let second = export(&video).expect("second export");

    assert_eq!(second, folder.0.join("TCD – épisode 1 (YouTube) 2.mp4"));
    assert_eq!(fs::read(&first).expect("premier relu"), first_bytes);
}

// US-039-3 – Export annulé à 30 % : aucun fichier à moitié écrit
#[test]
fn us_039_3_export_annule_a_30_pour_cent_aucun_fichier_a_moitie_ecrit() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "1280x720", 40, true);
    let original = fs::read(&video).expect("original lu");
    let cancel = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (raised, sink) = (Arc::clone(&cancel), Arc::clone(&seen));
    let progress = Box::new(move |percent: u8| {
        sink.lock().expect("avancement").push(percent);
        if percent >= 30 {
            raised.store(true, Ordering::Relaxed);
        }
    });

    let result = export_video(
        &ffmpeg(),
        &video,
        &ExportProfile::YOUTUBE.recipe(),
        ExportControl {
            cancel,
            progress,
            ..ExportControl::none()
        },
    );

    assert_eq!(result, Err(ExportError::Cancelled));
    let seen = seen.lock().expect("avancement");
    assert!(seen.iter().any(|percent| *percent >= 30), "{seen:?}");
    assert!(seen.windows(2).all(|pair| pair[0] < pair[1]), "{seen:?}");
    // Rien ne réapparaît après coup : aucun programme n'écrit encore.
    thread::sleep(Duration::from_secs(1));
    assert_eq!(file_names(&folder.0), [NAME]);
    assert_eq!(fs::read(&video).expect("original relu"), original);
}

// US-039-1 – Vidéo sans son : exportée sans piste son
#[test]
fn us_039_1_video_sans_son_exportee_sans_piste_son() {
    let folder = TempFolder::new();
    let video = folder.0.join("Muette.mp4");
    make_video(&video, "320x240", 1, false);

    let exported = export(&video).expect("export");

    let description = describe(&exported);
    assert!(description.contains("Video: h264"), "{description}");
    assert!(!description.contains("Audio:"), "{description}");
}

// US-039-1 – Nom avec accents, espaces et apostrophe : exporté normalement
#[test]
fn us_039_1_nom_avec_accents_espaces_et_apostrophe() {
    let folder = TempFolder::new();
    let video = folder.0.join("L'été d'Émile & Zoé (démo 100%).mp4");
    make_video(&video, "320x240", 1, true);

    let exported = export(&video).expect("export");

    assert_eq!(
        exported,
        folder
            .0
            .join("L'été d'Émile & Zoé (démo 100%) (YouTube).mp4")
    );
    assert!(exported.is_file());
}

// US-039-3 – Export en échec : aucun fichier à moitié écrit, original intact
#[test]
fn us_039_3_export_en_echec_aucun_fichier_a_moitie_ecrit() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    fs::create_dir_all(&folder.0).expect("dossier de test");
    fs::write(&video, b"pas une video").expect("faux fichier");

    let result = export(&video);

    assert_eq!(result, Err(ExportError::Failed));
    assert_eq!(file_names(&folder.0), [NAME]);
    assert_eq!(fs::read(&video).expect("original"), b"pas une video");
    let message = ExportError::Failed.message();
    assert!(!message.contains('\\') && !message.contains(".part"));
}

// US-039-3 – Wouzz quitté pendant un export : FFmpeg s'arrête avec lui, le reste est nettoyé au lancement
#[test]
fn us_039_3_wouzz_quitte_ffmpeg_s_arrete_et_le_reste_est_nettoye() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let part = folder.0.join(".Tuto (YouTube).mp4.part");
    let kept = folder.0.join("Tuto (YouTube).mp4");
    fs::write(&kept, b"export fini").expect("export existant");
    // Un export sans fin : seul l'arrêt du programme l'interrompt.
    let mut arguments: Vec<OsString> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-re",
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=320x240",
        "-c:v",
        "libx264",
        "-f",
        "mpegts",
    ]
    .map(OsString::from)
    .to_vec();
    arguments.push(part.clone().into());
    let mut process = FfmpegProcess::spawn(&ffmpeg(), &arguments).expect("lancé");
    let (output, errors) = process.take_output();
    let readers = [drain_lines(output, |_| {}), drain_lines(errors, |_| {})];
    for _ in 0..200 {
        if fs::metadata(&part).is_ok_and(|data| data.len() > 0) {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    assert!(part.is_file(), "ffmpeg écrit");

    // La fermeture du Job Object, comme à la fin de Wouzz.
    drop(process);
    for reader in readers {
        reader
            .join()
            .expect("sorties fermées : plus aucun programme");
    }
    thread::sleep(Duration::from_millis(500));
    let size = fs::metadata(&part).expect("reste").len();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(fs::metadata(&part).expect("reste").len(), size, "arrêté");

    clean_leftover_exports(&folder.0);

    assert_eq!(file_names(&folder.0), ["Tuto (YouTube).mp4"]);
}

/// Un faux `ffmpeg` : il fait travailler le vrai, puis abîme le fichier exporté et rend le code 0.
const DAMAGING_FFMPEG: &str = r#"
use std::{env, fs, process};
fn main() {
    let exe = env::current_exe().expect("chemin");
    let real = fs::read_to_string(exe.with_file_name("real.txt")).expect("vrai ffmpeg");
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let status = process::Command::new(real).args(&arguments).status().expect("lancé");
    if arguments.iter().any(|argument| argument == "-movflags") {
        let output = arguments.last().expect("sortie");
        let mut bytes = fs::read(output).expect("export");
        if exe.with_file_name("unreadable").exists() {
            bytes = b"illisible".to_vec();
        } else {
            bytes.truncate(bytes.len() / 2);
        }
        fs::write(output, bytes).expect("abîmé");
        process::exit(0);
    }
    process::exit(status.code().unwrap_or(1));
}
"#;

// US-039-3 – Export en échec : un fichier coupé ou illisible n'est pas publié, même avec le code 0
#[test]
fn us_039_3_sortie_tronquee_ou_illisible_jamais_publiee() {
    let (tool, folder) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(&tool.0).expect("dossier de test");
    let (source, program) = (tool.0.join("fake.rs"), tool.0.join("ffmpeg.exe"));
    fs::write(&source, DAMAGING_FFMPEG).expect("source");
    let status = Command::new("rustc")
        .args(["--edition", "2024", "-C", "debuginfo=0", "-o"])
        .arg(&program)
        .arg(&source)
        .status()
        .expect("rustc lancé");
    assert!(status.success(), "faux ffmpeg non compilé");
    let real = ffmpeg().into_os_string().into_string().expect("chemin");
    fs::write(tool.0.join("real.txt"), real).expect("vrai ffmpeg");
    let video = folder.0.join(NAME);
    make_video(&video, "320x240", 6, true);
    let export_damaged = || {
        export_video(
            &program,
            &video,
            &ExportProfile::LIGHT.recipe(),
            ExportControl::none(),
        )
    };

    assert_eq!(export_damaged(), Err(ExportError::Failed), "tronquée");
    assert_eq!(file_names(&folder.0), [NAME]);

    fs::write(tool.0.join("unreadable"), b"").expect("marque");
    assert_eq!(export_damaged(), Err(ExportError::Failed), "illisible");
    assert_eq!(file_names(&folder.0), [NAME]);
}

// US-039-1 – Son plus long que l'image, ou vidéo de quelques images : publiée normalement
#[test]
fn us_039_1_son_plus_long_ou_video_tres_courte_publiee() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    for (name, image, sound) in [("Longue voix.mp4", "2", "5"), ("Eclair.mp4", "0.1", "0.1")] {
        let video = folder.0.join(name);
        let status = Command::new(ffmpeg())
            .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"])
            .arg(format!("testsrc2=size=320x240:rate=30:duration={image}"))
            .args(["-f", "lavfi", "-i"])
            .arg(format!("sine=sample_rate=48000:duration={sound}"))
            .args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac"])
            .arg(&video)
            .status()
            .expect("ffmpeg lancé");
        assert!(status.success(), "vidéo de test non fabriquée");

        for profile in [ExportProfile::YOUTUBE, ExportProfile::LIGHT] {
            export_with(&video, profile).expect(name);
        }
    }
}

// US-039-3 – Vidéo supprimée avant l'export : un message le dit
#[test]
fn us_039_3_video_supprimee_avant_l_export_un_message_le_dit() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "320x240", 1, true);
    fs::remove_file(&video).expect("supprimée depuis l'Explorateur");

    let result = export(&video);

    assert_eq!(result, Err(ExportError::VideoNotFound));
    assert_eq!(
        source_file(ExportSource::Original, video.clone(), None),
        Err(ExportError::VideoNotFound)
    );
    assert!(file_names(&folder.0).is_empty(), "aucun fichier créé");
    let message = ExportError::VideoNotFound.message();
    assert!(message.contains("introuvable"), "{message}");
    assert!(!message.contains('\\'), "aucun chemin : {message}");
}
