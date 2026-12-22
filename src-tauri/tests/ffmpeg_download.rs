// US-039 (T99, @integration) : télécharger l'outil d'export quand il manque. Aucun test ne touche à
// Internet ni à la vraie archive : un serveur local (127.0.0.1) sert une petite archive fabriquée par
// le `tar.exe` de Windows, et un faux `ffmpeg.exe` compilé ici répond à `-encoders`. Tout vit dans des
// dossiers temporaires, jamais dans le vrai dossier de Wouzz.

mod common;

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread;

use common::TempFolder;
use wouzz_lib::features::captions::infrastructure::model_download::{DownloadError, ModelSpec};
use wouzz_lib::features::captions::infrastructure::sha256::Sha256;
use wouzz_lib::features::captions::infrastructure::winhttp_source::WinHttpSource;
use wouzz_lib::features::export::infrastructure::ffmpeg_download::{
    ArchiveSpec, FfmpegInstaller, InstallError, InstallStep,
};
use wouzz_lib::features::export::infrastructure::ffmpeg_locator::FfmpegLocator;

const PROGRAM_ENTRY: &str = "tool-1.0/bin/ffmpeg.exe";
const LICENSE_ENTRY: &str = "tool-1.0/LICENSE";
const LICENSE_TEXT: &str = "GNU GENERAL PUBLIC LICENSE";
/// Posé à côté du faux programme, il lui fait taire libx264.
const INCOMPLETE_MARKER: &str = "without-libx264";

const FAKE_FFMPEG: &str = r#"
fn main() {
    let exe = std::env::current_exe().expect("chemin");
    if !exe.with_file_name("without-libx264").exists() {
        println!(" V....D libx264              H.264");
    }
    println!(" A....D aac                  AAC");
    if !exe.with_file_name("without-divisible-by").exists() {
        println!("   force_divisible_by <int>        ..FV....... round the output size");
    }
}
"#;

/// Le faux `ffmpeg.exe`, compilé une seule fois pour tous les tests.
fn fake_ffmpeg() -> &'static [u8] {
    static PROGRAM: OnceLock<Vec<u8>> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let folder = TempFolder::new();
        fs::create_dir_all(&folder.0).expect("dossier de test");
        let source = folder.0.join("fake.rs");
        let program = folder.0.join("ffmpeg.exe");
        fs::write(&source, FAKE_FFMPEG).expect("source");
        let status = Command::new("rustc")
            .args(["--edition", "2024", "-C", "debuginfo=0", "-o"])
            .arg(&program)
            .arg(&source)
            .status()
            .expect("rustc lancé");
        assert!(status.success(), "faux ffmpeg non compilé");
        fs::read(&program).expect("faux ffmpeg")
    })
}

/// Une archive zip avec le faux programme et, si demandé, la licence.
fn archive(has_license: bool) -> Vec<u8> {
    let folder = TempFolder::new();
    let bin = folder.0.join("tool-1.0").join("bin");
    fs::create_dir_all(&bin).expect("dossier de test");
    fs::write(bin.join("ffmpeg.exe"), fake_ffmpeg()).expect("programme");
    fs::write(bin.join("ffplay.exe"), b"non demande").expect("autre fichier");
    if has_license {
        fs::write(folder.0.join("tool-1.0").join("LICENSE"), LICENSE_TEXT).expect("licence");
    }
    let zip = folder.0.join("tool.zip");
    let system = std::env::var("SystemRoot").expect("Windows");
    let status = Command::new(Path::new(&system).join("System32").join("tar.exe"))
        .args(["--format", "zip", "-cf"])
        .arg(&zip)
        .arg("-C")
        .arg(&folder.0)
        .arg("tool-1.0")
        .status()
        .expect("tar lancé");
    assert!(status.success(), "archive de test non fabriquée");
    fs::read(zip).expect("archive")
}

fn spec_for(bytes: &[u8]) -> ArchiveSpec {
    let mut hasher = Sha256::new().expect("CNG");
    hasher.update(bytes).expect("calcul");
    ArchiveSpec {
        file: ModelSpec {
            file_name: "tool.zip".to_string(),
            size: bytes.len() as u64,
            sha256: hasher.finish_hex().expect("empreinte"),
        },
        program_entry: PROGRAM_ENTRY.to_string(),
        license_entry: LICENSE_ENTRY.to_string(),
    }
}

/// Un serveur local : `/moved` redirige vers l'archive, `/gone` répond 404. Compte les requêtes.
struct Server {
    port: u16,
    requests: Arc<AtomicUsize>,
}

impl Server {
    fn serving(body: Vec<u8>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port local");
        let port = listener.local_addr().expect("adresse").port();
        let requests = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&requests);
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                count.fetch_add(1, Ordering::Relaxed);
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let line = String::from_utf8_lossy(&request[..read]);
                let (status, extra, content): (&str, String, &[u8]) =
                    if line.starts_with("GET /moved ") {
                        let location = format!("Location: http://127.0.0.1:{port}/tool.zip\r\n");
                        ("302 Found", location, b"")
                    } else if line.starts_with("GET /gone ") {
                        ("404 Not Found", String::new(), b"Not Found")
                    } else {
                        ("200 OK", String::new(), &body)
                    };
                let head = format!(
                    "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    content.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(content);
            }
        });
        Self { port, requests }
    }

    fn installer(&self, path: &str, spec: ArchiveSpec, data: &TempFolder) -> FfmpegInstaller {
        let source = WinHttpSource::new("127.0.0.1", path, self.port, false);
        FfmpegInstaller::new(Arc::new(source), spec, data.0.clone())
    }
}

fn install(installer: &FfmpegInstaller) -> Result<PathBuf, InstallError> {
    installer.install(&AtomicBool::new(false), &mut |_| {})
}

/// Le locator de Wouzz, avec ce PATH et le dossier de données du test.
fn locator(path_folder: &Path, data: &TempFolder) -> FfmpegLocator {
    FfmpegLocator::new(path_folder.as_os_str(), data.0.join("ffmpeg"))
}

/// Tous les fichiers et dossiers sous `folder`, en chemins relatifs.
fn everything_in(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        for inner in everything_in(&entry.path()) {
            found.push(format!("{name}/{inner}"));
        }
        found.push(name);
    }
    found.sort();
    found
}

const INSTALLED: [&str; 3] = ["ffmpeg", "ffmpeg/LICENSE", "ffmpeg/ffmpeg.exe"];

// US-039-2 – Outil installé mais incomplet : Wouzz ne le reprend pas
#[test]
fn us_039_2_outil_installe_mais_incomplet_wouzz_ne_le_reprend_pas() {
    let (installed, data) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(&installed.0).expect("dossier de test");
    fs::write(installed.0.join("ffmpeg.exe"), fake_ffmpeg()).expect("outil installé");
    fs::write(installed.0.join(INCOMPLETE_MARKER), b"").expect("marque");
    let before = everything_in(&installed.0);

    assert_eq!(
        locator(&installed.0, &data).find(&AtomicBool::new(false)),
        None,
        "à télécharger"
    );

    let zip = archive(true);
    let server = Server::serving(zip.clone());
    let program = install(&server.installer("/tool.zip", spec_for(&zip), &data));

    let expected = data.0.join("ffmpeg").join("ffmpeg.exe");
    assert_eq!(program, Ok(expected.clone()));
    assert_eq!(
        locator(&installed.0, &data).find(&AtomicBool::new(false)),
        Some(expected)
    );
    assert_eq!(everything_in(&installed.0), before, "outil installé intact");
    assert_eq!(
        fs::read(installed.0.join("ffmpeg.exe")).expect("lecture"),
        fake_ffmpeg()
    );
}

// US-039-2 – Outil installé mais incomplet : Wouzz ne le reprend pas
// Avant FFmpeg 4.3 : les encodeurs sont là, mais pas l'option dont deux profils ont besoin.
#[test]
fn us_039_2_outil_trop_ancien_wouzz_ne_le_reprend_pas() {
    let (installed, data) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(&installed.0).expect("dossier de test");
    fs::write(installed.0.join("ffmpeg.exe"), fake_ffmpeg()).expect("outil installé");
    let found = locator(&installed.0, &data).find(&AtomicBool::new(false));
    assert_eq!(found, Some(installed.0.join("ffmpeg.exe")), "complet");

    fs::write(installed.0.join("without-divisible-by"), b"").expect("marque");

    let found = locator(&installed.0, &data).find(&AtomicBool::new(false));
    assert_eq!(found, None, "à télécharger");
}

#[test]
fn us_039_2_recherche_abandonnee_rien_n_est_retenu() {
    let (installed, data) = (TempFolder::new(), TempFolder::new());
    fs::create_dir_all(&installed.0).expect("dossier de test");
    fs::write(installed.0.join("ffmpeg.exe"), fake_ffmpeg()).expect("outil installé");

    let found = locator(&installed.0, &data).find(&AtomicBool::new(true));

    assert_eq!(found, None);
}

// US-039-2 – Fichier reçu différent de celui attendu : refusé et effacé
#[test]
fn us_039_2_fichier_recu_different_refuse_et_efface() {
    let zip = archive(true);
    let mut tampered = zip.clone();
    let middle = tampered.len() / 2;
    tampered[middle] ^= 0xff;
    let mut longer = zip.clone();
    longer.extend_from_slice(b"en trop");
    for received in [tampered, longer] {
        let data = TempFolder::new();
        let server = Server::serving(received);
        let mut steps = Vec::new();

        let outcome = server
            .installer("/tool.zip", spec_for(&zip), &data)
            .install(&AtomicBool::new(false), &mut |step| steps.push(step));

        assert_eq!(
            outcome,
            Err(InstallError::Download(DownloadError::Corrupted))
        );
        assert!(!steps.contains(&InstallStep::Installing), "jamais ouvert");
        assert!(everything_in(&data.0).is_empty(), "rien n'est gardé");
    }
}

#[test]
fn us_039_2_annulation_a_chaque_etape_ne_laisse_rien() {
    let zip = archive(true);
    for stop_when_installing in [false, true] {
        let data = TempFolder::new();
        let server = Server::serving(zip.clone());
        let cancel = AtomicBool::new(false);

        let outcome = server
            .installer("/tool.zip", spec_for(&zip), &data)
            .install(&cancel, &mut |step| {
                if (step == InstallStep::Installing) == stop_when_installing {
                    cancel.store(true, Ordering::Relaxed);
                }
            });

        assert_eq!(outcome, Err(InstallError::CANCELLED));
        assert!(everything_in(&data.0).is_empty(), "{stop_when_installing}");
    }
}

#[test]
fn us_039_2_second_passage_sans_telechargement() {
    let (no_path, data) = (TempFolder::new(), TempFolder::new());
    let zip = archive(true);
    let server = Server::serving(zip.clone());
    // Les restes d'un arrêt brutal ne gênent pas et ne sont jamais repris.
    let leftover = data.0.join("ffmpeg-download").join("extracted");
    fs::create_dir_all(&leftover).expect("reste");
    fs::write(leftover.join("ffmpeg.exe"), b"incomplet").expect("reste");
    assert_eq!(
        locator(&no_path.0, &data).find(&AtomicBool::new(false)),
        None
    );

    install(&server.installer("/tool.zip", spec_for(&zip), &data)).expect("installé");

    let found = locator(&no_path.0, &data)
        .find(&AtomicBool::new(false))
        .expect("outil repris");
    assert_eq!(fs::read(found).expect("programme"), fake_ffmpeg());
    assert_eq!(server.requests.load(Ordering::Relaxed), 1);
    assert_eq!(everything_in(&data.0), INSTALLED, "ni archive ni restes");
    assert_eq!(
        fs::read_to_string(data.0.join("ffmpeg").join("LICENSE")).expect("licence"),
        LICENSE_TEXT
    );
}

#[test]
fn us_039_2_redirection_suivie_et_archive_retiree_signalee() {
    let zip = archive(true);
    let server = Server::serving(zip.clone());
    let (data, empty) = (TempFolder::new(), TempFolder::new());

    install(&server.installer("/moved", spec_for(&zip), &data)).expect("redirection");
    let gone = install(&server.installer("/gone", spec_for(&zip), &empty));

    assert_eq!(everything_in(&data.0), INSTALLED);
    assert_eq!(
        gone,
        Err(InstallError::Download(DownloadError::Unavailable))
    );
    assert!(everything_in(&empty.0).is_empty());
}

#[test]
fn us_039_2_hors_ligne_rien_n_est_garde() {
    let data = TempFolder::new();
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("port local")
        .local_addr()
        .expect("adresse")
        .port();
    let source = WinHttpSource::new("127.0.0.1", "/tool.zip", port, false);
    let installer = FfmpegInstaller::new(Arc::new(source), spec_for(b"abc"), data.0.clone());

    let outcome = install(&installer);

    assert_eq!(outcome, Err(InstallError::Download(DownloadError::Offline)));
    assert!(everything_in(&data.0).is_empty());
}

#[test]
fn us_039_2_archive_sans_la_licence_rien_n_est_mis_en_place() {
    let data = TempFolder::new();
    let zip = archive(false);
    let server = Server::serving(zip.clone());

    let outcome = install(&server.installer("/tool.zip", spec_for(&zip), &data));

    assert_eq!(outcome, Err(InstallError::Unusable));
    assert!(everything_in(&data.0).is_empty());
}
