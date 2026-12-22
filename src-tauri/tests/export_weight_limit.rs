// US-040-4 (@integration) : l'export sous une limite de poids, avec le vrai `ffmpeg` du PC. Les vidéos
// sont des mires couvertes de bruit, difficiles à compresser pour que la limite contraigne vraiment,
// fabriquées dans un dossier temporaire : aucune donnée réelle, aucun accès réseau.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::TempFolder;
use wouzz_lib::features::export::domain::export_profile::ExportProfile;
use wouzz_lib::features::export::domain::profile_settings::{
    ExportRecipe, ProfileSettings, SoundQuality,
};
use wouzz_lib::features::export::infrastructure::export_video::{
    ExportControl, ExportError, export_video,
};
use wouzz_lib::features::export::infrastructure::ffmpeg_locator::FfmpegLocator;
use wouzz_lib::features::export::infrastructure::pass_logs::clean_leftover_passes;

const NAME: &str = "TCD – épisode 1.mp4";
const EXPORTED: &str = "TCD – épisode 1 (Taille maximale).mp4";
const MEGABYTE: u64 = 1_000_000;

fn ffmpeg() -> PathBuf {
    FfmpegLocator::for_app().find(&AtomicBool::new(false)).expect(
        "FFmpeg introuvable : ces tests exigent un ffmpeg avec libx264 et aac, dans le PATH ou dans %LOCALAPPDATA%\\Wouzz\\ffmpeg",
    )
}

/// Une mire de `seconds` secondes et un son ; `noise` (0 à 100) la rend difficile à compresser.
fn make_video(path: &Path, size: &str, seconds: u32, noise: u32) {
    fs::create_dir_all(path.parent().expect("dossier")).expect("dossier de test");
    let status = Command::new(ffmpeg())
        .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg(format!(
            "testsrc2=size={size}:rate=30:duration={seconds},noise=alls={noise}:allf=t+u"
        ))
        .args(["-f", "lavfi", "-i"])
        .arg(format!("sine=sample_rate=48000:duration={seconds}"))
        .args(["-c:a", "aac", "-c:v", "libx264", "-preset", "ultrafast"])
        .args(["-crf", "14", "-pix_fmt", "yuv420p"])
        .arg(path)
        .status()
        .expect("ffmpeg lancé");
    assert!(status.success(), "vidéo de test non fabriquée");
}

/// « Taille maximale » avec cette limite.
fn maximum_size(megabytes: u32) -> ExportRecipe {
    let profile = ExportProfile::MAX_SIZE;
    let settings = ProfileSettings {
        max_megabytes: Some(megabytes),
        ..profile.default_settings()
    };
    settings.recipe(profile, profile.label)
}

/// Ce qu'un export a annoncé.
#[derive(Default)]
struct Seen {
    percents: Mutex<Vec<u8>>,
}

impl Seen {
    fn percents(&self) -> Vec<u8> {
        self.percents.lock().expect("avancement").clone()
    }

    fn assert_never_goes_back(&self) {
        let percents = self.percents();
        assert!(
            percents.windows(2).all(|pair| pair[0] < pair[1]),
            "{percents:?}"
        );
    }
}

/// Un suivi dont les journaux de passe vont dans un dossier du test, au nom accentué et espacé.
fn control(logs: &TempFolder, seen: &Arc<Seen>) -> ExportControl {
    let sink = Arc::clone(seen);
    ExportControl {
        cancel: Arc::new(AtomicBool::new(false)),
        progress: Box::new(move |percent| sink.percents.lock().expect("avancement").push(percent)),
        passes_root: passes_root(logs),
    }
}

fn passes_root(logs: &TempFolder) -> PathBuf {
    logs.0.join("Émile & ses passes (100%)")
}

fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn size(path: &Path) -> u64 {
    fs::metadata(path).expect("fichier").len()
}

/// Exporte et vérifie ce qui vaut pour toute réussite ; rend le poids obtenu.
fn export_under(video: &Path, megabytes: u32) -> u64 {
    let (logs, seen) = (TempFolder::new(), Arc::new(Seen::default()));
    let original = size(video);

    let exported = export_video(
        &ffmpeg(),
        video,
        &maximum_size(megabytes),
        control(&logs, &seen),
    )
    .expect("export");

    let weight = size(&exported);
    println!("limite {megabytes} Mo, source {original} octets : {weight} octets");
    assert!(weight <= u64::from(megabytes) * MEGABYTE, "{weight}");
    assert!(passes_root(&logs).is_dir(), "deux passes");
    assert!(names(&passes_root(&logs)).is_empty(), "journaux effacés");
    seen.assert_never_goes_back();
    let percents = seen.percents();
    assert!(percents.contains(&50), "{percents:?}");
    assert!(percents.iter().all(|percent| *percent <= 99));
    weight
}

// US-040-4 – Limite de 25 Mo : le fichier pèse 25 Mo au plus
#[test]
fn us_040_4_limite_de_25_mo_le_fichier_pese_25_mo_au_plus() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "1280x720", 4, 80);
    assert!(size(&video) > 25 * MEGABYTE, "la limite doit contraindre");

    let weight = export_under(&video, 25);

    assert!(weight > 15 * MEGABYTE, "la place est employée : {weight}");
    assert_eq!(
        names(&folder.0),
        [EXPORTED, NAME],
        "aucun fichier de travail"
    );

    // La limite la plus basse qu'on puisse saisir.
    let small = folder.0.join("Court.mp4");
    make_video(&small, "640x360", 3, 60);
    assert!(size(&small) > 3 * MEGABYTE);
    assert!(export_under(&small, 1) > MEGABYTE / 2);
}

// US-040-4 – Limite trop basse : refusée avant l'export
#[test]
fn us_040_4_limite_trop_basse_refusee_avant_l_export() {
    let (folder, logs) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join(NAME);
    // 60 minutes à une image par seconde : longue, et vite fabriquée.
    let status = Command::new(ffmpeg())
        .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg("testsrc2=size=64x64:rate=1:duration=3600")
        .args(["-c:v", "libx264", "-preset", "ultrafast"])
        .arg(&video)
        .status()
        .expect("ffmpeg lancé");
    assert!(status.success(), "vidéo de test non fabriquée");
    let seen = Arc::new(Seen::default());

    let result = export_video(&ffmpeg(), &video, &maximum_size(1), control(&logs, &seen));

    assert_eq!(result, Err(ExportError::LimitTooLow));
    assert!(ExportError::LimitTooLow.message().contains("trop basse"));
    assert_eq!(names(&folder.0), [NAME], "aucun fichier créé");
    assert!(!passes_root(&logs).exists(), "rien n'a été encodé");
    assert!(seen.percents().is_empty());
}

#[test]
fn a_video_without_sound_is_exported_under_its_limit() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join(NAME);
    let status = Command::new(ffmpeg())
        .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg("testsrc2=size=320x240:rate=30:duration=20,noise=alls=60:allf=t+u")
        .args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&video)
        .status()
        .expect("ffmpeg lancé");
    assert!(status.success(), "vidéo de test non fabriquée");
    assert!(size(&video) > MEGABYTE);
    // 1 Mo pour 20 s avec le son « élevé » demandé : refusé si son débit était réservé.
    let profile = ExportProfile::MAX_SIZE;
    let recipe = ProfileSettings {
        max_megabytes: Some(1),
        sound: SoundQuality::High,
        ..profile.default_settings()
    }
    .recipe(profile, profile.label);
    let (logs, seen) = (TempFolder::new(), Arc::new(Seen::default()));

    let exported = export_video(&ffmpeg(), &video, &recipe, control(&logs, &seen)).expect("export");

    assert!(size(&exported) <= MEGABYTE, "{}", size(&exported));
}

#[test]
fn a_light_video_already_under_the_limit_is_not_refused_as_too_low() {
    let folder = TempFolder::new();
    fs::create_dir_all(&folder.0).expect("dossier de test");
    let video = folder.0.join(NAME);
    // Une image fixe d'une minute : bien moins de 1 Mo, et un débit sous le plancher.
    let status = Command::new(ffmpeg())
        .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg("color=c=blue:size=320x240:rate=30:duration=60")
        .args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&video)
        .status()
        .expect("ffmpeg lancé");
    assert!(status.success(), "vidéo de test non fabriquée");
    assert!(size(&video) < MEGABYTE);

    export_under(&video, 1);
}

#[test]
fn a_video_already_under_the_limit_is_not_inflated() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "640x360", 4, 10);
    let original = size(&video);

    let weight = export_under(&video, 500);

    assert!(weight <= original * 11 / 10, "{weight} pour {original}");
}

#[test]
fn cancelling_either_pass_leaves_no_file_and_no_log() {
    let folder = TempFolder::new();
    let video = folder.0.join(NAME);
    make_video(&video, "1280x720", 8, 60);

    // Pendant la première passe (sous 50 %), puis pendant la seconde (au-delà).
    for from in [1, 51] {
        let logs = TempFolder::new();
        let root = passes_root(&logs);
        let cancel = Arc::new(AtomicBool::new(false));
        let logs_seen = Arc::new(Mutex::new(Vec::new()));
        let (raised, sink, watched) = (Arc::clone(&cancel), Arc::clone(&logs_seen), root.clone());
        let progress = Box::new(move |percent: u8| {
            if percent >= from && !raised.load(Ordering::Relaxed) {
                let files = names(&watched)
                    .iter()
                    .flat_map(|pass| names(&watched.join(pass)))
                    .collect::<Vec<_>>();
                sink.lock().expect("journaux").push((percent, files));
                raised.store(true, Ordering::Relaxed);
            }
        });
        let control = ExportControl {
            cancel,
            progress,
            passes_root: root.clone(),
        };

        let result = export_video(&ffmpeg(), &video, &maximum_size(10), control);

        assert_eq!(result, Err(ExportError::Cancelled), "à partir de {from} %");
        let logs_seen = logs_seen.lock().expect("journaux");
        println!("annulé à : {logs_seen:?}");
        let (percent, files) = logs_seen.first().expect("annulation demandée");
        assert_eq!(*percent > 50, from > 50, "{percent}");
        if from > 50 {
            assert!(files.iter().any(|file| file == "passe-0.log"), "{files:?}");
        }
        assert!(names(&root).is_empty(), "journaux effacés");
        assert_eq!(names(&folder.0), [NAME]);
    }
}

/// Un faux `ffmpeg` : il fait travailler le vrai, puis alourdit les premiers essais de la seconde
/// passe (un bloc « free », que les lecteurs sautent) et note le débit demandé à chacun.
const PADDING_FFMPEG: &str = r#"
use std::io::Write;
use std::{env, fs, process};
fn main() {
    let exe = env::current_exe().expect("chemin");
    let read = |name: &str| fs::read_to_string(exe.with_file_name(name)).unwrap_or_default();
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let status = process::Command::new(read("real.txt")).args(&arguments).status().expect("lancé");
    let value = |flag: &str| {
        let position = arguments.iter().position(|argument| argument == flag)?;
        arguments.get(position + 1)?.to_str()
    };
    if value("-pass") == Some("2") {
        let mut calls = read("calls.txt");
        calls.push_str(value("-b:v").expect("débit"));
        calls.push('\n');
        fs::write(exe.with_file_name("calls.txt"), &calls).expect("note");
        if calls.lines().count() <= read("padded.txt").parse().expect("nombre") {
            let output = arguments.last().expect("sortie");
            let mut file = fs::OpenOptions::new().append(true).open(output).expect("export");
            let size = 1_100_000u32 - file.metadata().expect("taille").len() as u32;
            file.write_all(&size.to_be_bytes()).expect("alourdi");
            file.write_all(b"free").expect("alourdi");
            file.write_all(&vec![0; size as usize - 8]).expect("alourdi");
        }
    }
    process::exit(status.code().unwrap_or(1));
}
"#;

/// Le faux `ffmpeg`, compilé dans `folder`.
fn padding_ffmpeg(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("dossier de test");
    let (source, program) = (folder.join("fake.rs"), folder.join("ffmpeg.exe"));
    fs::write(&source, PADDING_FFMPEG).expect("source");
    let status = Command::new("rustc")
        .args(["--edition", "2024", "-C", "debuginfo=0", "-o"])
        .arg(&program)
        .arg(&source)
        .status()
        .expect("rustc lancé");
    assert!(status.success(), "faux ffmpeg non compilé");
    let real = ffmpeg().into_os_string().into_string().expect("chemin");
    fs::write(folder.join("real.txt"), real).expect("vrai ffmpeg");
    program
}

#[test]
fn a_file_over_the_limit_is_encoded_again_lighter_three_times_at_most() {
    let (tool, folder) = (TempFolder::new(), TempFolder::new());
    let program = padding_ffmpeg(&tool.0);
    let video = folder.0.join(NAME);
    make_video(&video, "640x360", 3, 60);
    // Le nombre d'essais alourdis au-delà de la limite, puis ce qu'on attend.
    for (padded, attempts) in [(1, 2), (9, 3)] {
        fs::write(tool.0.join("padded.txt"), padded.to_string()).expect("réglage");
        let _ = fs::remove_file(tool.0.join("calls.txt"));
        let (logs, seen) = (TempFolder::new(), Arc::new(Seen::default()));

        let result = export_video(&program, &video, &maximum_size(1), control(&logs, &seen));

        let calls = fs::read_to_string(tool.0.join("calls.txt")).expect("essais");
        let rates: Vec<u64> = calls
            .lines()
            .map(|rate| rate.parse().expect("débit"))
            .collect();
        println!("débits essayés : {rates:?}");
        assert_eq!(rates.len(), attempts);
        assert!(rates.windows(2).all(|pair| pair[1] < pair[0]), "{rates:?}");
        seen.assert_never_goes_back();
        assert!(names(&passes_root(&logs)).is_empty(), "journaux effacés");
        if padded < 3 {
            let exported = result.expect("export au second essai");
            assert!(size(&exported) <= MEGABYTE);
            fs::remove_file(exported).expect("retiré");
        } else {
            assert_eq!(result, Err(ExportError::OverLimit));
        }
        assert_eq!(names(&folder.0), [NAME], "aucun fichier trop lourd");
    }
}

#[test]
fn logs_left_by_an_interrupted_export_are_removed_at_launch() {
    let logs = TempFolder::new();
    let root = passes_root(&logs);
    fs::create_dir_all(root.join("123-0")).expect("reste");
    fs::write(root.join("123-0").join("passe-0.log.mbtree"), b"reste").expect("journal");
    let others = ["123", "123-a", "Mes photos", "a-1"];
    for other in others {
        fs::create_dir_all(root.join(other)).expect("autre dossier");
    }

    clean_leftover_passes(&root);

    assert_eq!(names(&root), others);
}

#[test]
fn a_root_replaced_by_a_junction_is_not_followed() {
    let (target, links) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(target.0.join("123-0")).expect("cible");
    fs::create_dir_all(&links.0).expect("dossier de test");
    let junction = links.0.join("export-passes");
    // Une jonction se crée sans droit d'administrateur.
    let status = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([&junction, &target.0])
        .status()
        .expect("mklink lancé");
    assert!(status.success(), "jonction non créée");

    clean_leftover_passes(&junction);

    assert_eq!(names(&target.0), ["123-0"]);
    fs::remove_dir(&junction).expect("jonction retirée");
}
