// US-041 (T104) : vérifier si une version plus récente est publiée. GitHub est remplacé par un petit
// serveur local (127.0.0.1) : aucun test ne touche au réseau d'Internet.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use wouzz_lib::features::captions::infrastructure::winhttp_source::WinHttpSource;
use wouzz_lib::features::updates::domain::app_version::AppVersion;
use wouzz_lib::features::updates::domain::update_status::UpdateStatus;
use wouzz_lib::features::updates::infrastructure::github_release::{
    GithubRelease, release_page_url,
};
use wouzz_lib::features::updates::{CheckOrigin, UpdateService};

const OK: &str = "HTTP/1.1 200 OK";

/// Sert une seule réponse, puis s'arrête.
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

/// Wouzz en version `installed`, face à un serveur qui répond `body`.
fn service(installed: &str, status_line: &'static str, body: Vec<u8>) -> UpdateService {
    let port = serve_once(status_line, body);
    let source = WinHttpSource::new("127.0.0.1", "/latest", port, false);
    UpdateService::new(
        version(installed),
        Box::new(GithubRelease::new(Box::new(source))),
    )
}

fn version(text: &str) -> AppVersion {
    AppVersion::parse(text).expect("version du test")
}

/// La réponse de GitHub, réduite à ce qui compte ; l'adresse qu'elle donne ne doit pas servir.
fn release(tag: &str) -> Vec<u8> {
    format!(r#"{{"tag_name":"{tag}","html_url":"https://exemple.invalid/piege"}}"#).into_bytes()
}

// US-041-1 – Version plus récente publiée : elle est annoncée avec sa page de téléchargement
#[test]
fn newer_published_version_is_announced_with_its_download_page() {
    let service = service("0.2.0", OK, release("v0.3.0"));

    let status = service.check(CheckOrigin::Launch);

    assert_eq!(status, UpdateStatus::Available(version("0.3.0")));
    assert_eq!(service.status(), status);
    assert_eq!(
        release_page_url(status.available_version().expect("version annoncée")),
        "https://github.com/jdelauney/wouzz/releases/tag/v0.3.0"
    );
}

// US-041-2 – Comparaison de la version installée et de la version publiée
#[test]
fn installed_and_published_versions_are_compared_number_by_number() {
    let cases = [
        ("0.2.0", "v0.2.0", UpdateStatus::UpToDate),
        ("0.3.0", "v0.2.0", UpdateStatus::UpToDate),
        (
            "0.9.0",
            "v0.10.0",
            UpdateStatus::Available(version("0.10.0")),
        ),
    ];
    for (installed, published, expected) in cases {
        let service = service(installed, OK, release(published));

        let status = service.check(CheckOrigin::Launch);

        assert_eq!(status, expected, "{installed} face à {published}");
    }
}

/// Des réponses dont on ne peut tirer aucun numéro de version.
fn unreadable_answers() -> Vec<(&'static str, Vec<u8>)> {
    let mut too_big = release("v9.0.0");
    too_big.resize(256 * 1024 + 1, b' ');
    vec![
        (OK, b"pas du JSON".to_vec()),
        (OK, br#"{"name":"v9.0.0"}"#.to_vec()),
        (OK, release("derniere")),
        (OK, release("v9.0")),
        (OK, release("v9.0.0-beta")),
        (OK, release("v9.0.0/../../autre")),
        (OK, too_big),
        ("HTTP/1.1 403 Forbidden", release("v9.0.0")),
    ]
}

// US-041-3 – Réponse illisible : la vérification échoue proprement
#[test]
fn unreadable_answer_fails_cleanly_and_announces_nothing() {
    for (index, (status_line, body)) in unreadable_answers().into_iter().enumerate() {
        let service = service("0.2.0", status_line, body);

        let status = service.check(CheckOrigin::OnDemand);

        assert_eq!(status, UpdateStatus::Failed, "réponse {index}");
        assert_eq!(status.available_version(), None, "réponse {index}");
    }
}

// US-041-3 – Au lancement, l'échec ne laisse rien à afficher
#[test]
fn unreadable_answer_at_launch_leaves_nothing_to_show() {
    let service = service("0.2.0", OK, b"pas du JSON".to_vec());

    let status = service.check(CheckOrigin::Launch);

    assert_eq!(status, UpdateStatus::Idle);
}
