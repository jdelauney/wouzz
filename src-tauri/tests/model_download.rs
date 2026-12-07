// US-012 (T39) : télécharger le modèle une seule fois. La source est une doublure : aucun test ne
// touche au réseau d'Internet, ni au vrai dossier des modèles (dossier temporaire). Les derniers tests
// parlent à un petit serveur local (127.0.0.1) pour prouver l'adaptateur WinHTTP.

mod common;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

use common::TempFolder;
use wouzz_lib::features::captions::infrastructure::model_download::{
    DownloadError, DownloadOutcome, ModelDownloader, ModelSource, ModelSpec, SourceError,
};
use wouzz_lib::features::captions::infrastructure::sha256::Sha256;
use wouzz_lib::features::captions::infrastructure::winhttp_source::WinHttpSource;

const FILE_NAME: &str = "ggml-test.bin";

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new().expect("CNG");
    hasher.update(bytes).expect("calcul");
    hasher.finish_hex().expect("empreinte")
}

fn model_bytes() -> Vec<u8> {
    (0..1_000u32).map(|n| (n % 251) as u8).collect()
}

fn spec_for(bytes: &[u8]) -> ModelSpec {
    ModelSpec {
        file_name: FILE_NAME.to_string(),
        size: bytes.len() as u64,
        sha256: sha256_hex(bytes),
    }
}

/// Une doublure de Hugging Face : sert `data` par blocs, coupée à `cut_at` octets si demandé.
struct FakeSource {
    data: Vec<u8>,
    cut_at: Option<usize>,
    error: Option<SourceError>,
    calls: AtomicUsize,
}

impl FakeSource {
    fn serving(data: Vec<u8>) -> Self {
        Self {
            data,
            cut_at: None,
            error: None,
            calls: AtomicUsize::new(0),
        }
    }
}

impl ModelSource for FakeSource {
    fn fetch(&self, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), SourceError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if let Some(error) = self.error {
            return Err(error);
        }
        let end = self.cut_at.unwrap_or(self.data.len());
        for chunk in self.data[..end].chunks(100) {
            if !sink(chunk) {
                return Ok(());
            }
        }
        match self.cut_at {
            Some(_) => Err(SourceError::Interrupted),
            None => Ok(()),
        }
    }
}

/// Ce qui reste dans le dossier des modèles : les noms de fichiers.
fn files_in(folder: &TempFolder) -> Vec<String> {
    std::fs::read_dir(&folder.0)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn downloader(source: Arc<FakeSource>, spec: ModelSpec, folder: &TempFolder) -> ModelDownloader {
    ModelDownloader::new(source, spec, folder.0.clone())
}

#[test]
fn sha256_of_abc_is_the_known_value() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn model_is_downloaded_verified_and_placed() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    let downloader = downloader(
        Arc::new(FakeSource::serving(bytes.clone())),
        spec_for(&bytes),
        &folder,
    );
    let mut percents = Vec::new();

    let outcome = downloader.ensure(&AtomicBool::new(false), &mut |percent| {
        percents.push(percent)
    });

    assert_eq!(outcome, Ok(DownloadOutcome::Downloaded));
    assert_eq!(
        std::fs::read(downloader.model_path()).expect("modèle"),
        bytes
    );
    assert_eq!(percents.last(), Some(&100));
    assert_eq!(files_in(&folder), vec![FILE_NAME.to_string()]);
}

#[test]
fn interrupted_download_keeps_nothing() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    let source = FakeSource {
        cut_at: Some(600),
        ..FakeSource::serving(bytes.clone())
    };
    let downloader = downloader(Arc::new(source), spec_for(&bytes), &folder);

    let outcome = downloader.ensure(&AtomicBool::new(false), &mut |_| {});

    assert_eq!(outcome, Err(DownloadError::Interrupted));
    assert!(files_in(&folder).is_empty(), "aucun fichier, même partiel");
    assert!(!downloader.is_present());
}

#[test]
fn wrong_fingerprint_is_refused_and_erased() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    let mut spec = spec_for(&bytes);
    spec.sha256 = sha256_hex(b"un autre fichier");
    let downloader = downloader(Arc::new(FakeSource::serving(bytes)), spec, &folder);

    let outcome = downloader.ensure(&AtomicBool::new(false), &mut |_| {});

    assert_eq!(outcome, Err(DownloadError::Corrupted));
    assert!(files_in(&folder).is_empty(), "le fichier abîmé est effacé");
}

#[test]
fn present_model_is_not_downloaded_again() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    std::fs::create_dir_all(&folder.0).expect("dossier");
    std::fs::write(folder.0.join(FILE_NAME), &bytes).expect("modèle déjà posé");
    let source = Arc::new(FakeSource::serving(bytes.clone()));
    let downloader = downloader(Arc::clone(&source), spec_for(&bytes), &folder);

    let outcome = downloader.ensure(&AtomicBool::new(false), &mut |_| {});

    assert_eq!(outcome, Ok(DownloadOutcome::AlreadyPresent));
    assert_eq!(
        source.calls.load(Ordering::Relaxed),
        0,
        "aucun accès réseau"
    );
}

#[test]
fn offline_source_gives_offline_and_keeps_nothing() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    let source = FakeSource {
        error: Some(SourceError::Offline),
        ..FakeSource::serving(bytes.clone())
    };
    let downloader = downloader(Arc::new(source), spec_for(&bytes), &folder);

    let outcome = downloader.ensure(&AtomicBool::new(false), &mut |_| {});

    assert_eq!(outcome, Err(DownloadError::Offline));
    assert!(files_in(&folder).is_empty());
}

#[test]
fn cancelled_download_keeps_nothing() {
    let folder = TempFolder::new();
    let bytes = model_bytes();
    let downloader = downloader(
        Arc::new(FakeSource::serving(bytes.clone())),
        spec_for(&bytes),
        &folder,
    );

    let outcome = downloader.ensure(&AtomicBool::new(true), &mut |_| {});

    assert_eq!(outcome, Err(DownloadError::Cancelled));
    assert!(files_in(&folder).is_empty());
}

/// Un serveur HTTP local qui répond une fois `status_line` puis `body`, et rend son port.
fn serve_once(status_line: &'static str, body: Vec<u8>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("port local");
    let port = listener.local_addr().expect("adresse").port();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("connexion");
        let mut request = [0u8; 2048];
        let _ = stream.read(&mut request);
        let head = format!(
            "{status_line}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
    });
    port
}

fn read_through(source: &WinHttpSource) -> (Result<(), SourceError>, Vec<u8>) {
    let mut received = Vec::new();
    let result = source.fetch(&mut |chunk| {
        received.extend_from_slice(chunk);
        true
    });
    (result, received)
}

#[test]
fn winhttp_reads_the_body_served_locally() {
    let body = model_bytes();
    let port = serve_once("HTTP/1.1 200 OK", body.clone());

    let (result, received) = read_through(&WinHttpSource::new("127.0.0.1", "/m.bin", port, false));

    assert_eq!(result, Ok(()));
    assert_eq!(received, body);
}

#[test]
fn winhttp_reports_a_refusing_server_as_unavailable() {
    let port = serve_once("HTTP/1.1 404 Not Found", b"non".to_vec());

    let (result, _) = read_through(&WinHttpSource::new("127.0.0.1", "/m.bin", port, false));

    assert_eq!(result, Err(SourceError::Unavailable));
}

#[test]
fn winhttp_reports_an_unreachable_server_as_offline() {
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("port local")
        .local_addr()
        .expect("adresse")
        .port();

    let (result, _) = read_through(&WinHttpSource::new("127.0.0.1", "/m.bin", port, false));

    assert_eq!(result, Err(SourceError::Offline));
}
