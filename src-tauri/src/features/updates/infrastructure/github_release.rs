// La dernière version publiée de Wouzz, lue dans l'API publique de GitHub (elle ignore brouillons et
// préversions). Seul le numéro est pris dans la réponse : aucune adresse n'en est reprise.

use serde::Deserialize;

use crate::features::captions::infrastructure::model_download::ModelSource;
use crate::features::captions::infrastructure::winhttp_source::WinHttpSource;
use crate::features::updates::ReleaseSource;
use crate::features::updates::domain::app_version::AppVersion;

/// Adresses fixes du code : rien n'est construit avec une saisie ou avec la réponse.
const API_HOST: &str = "api.github.com";
const LATEST_RELEASE_PATH: &str = "/repos/jdelauney/wouzz/releases/latest";
const HTTPS_PORT: u16 = 443;
const RELEASE_PAGES: &str = "https://github.com/jdelauney/wouzz/releases/tag/";
/// Une réponse normale pèse quelques kilo-octets : au-delà, elle est refusée.
const MAX_BODY_SIZE: usize = 256 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// La page de téléchargement d'une version, construite à partir de ses trois nombres seulement.
pub fn release_page_url(version: AppVersion) -> String {
    format!("{RELEASE_PAGES}v{version}")
}

pub struct GithubRelease {
    source: Box<dyn ModelSource>,
}

impl GithubRelease {
    pub fn new(source: Box<dyn ModelSource>) -> Self {
        Self { source }
    }

    /// L'API de GitHub, en HTTPS.
    pub fn official() -> Self {
        let source = WinHttpSource::new(API_HOST, LATEST_RELEASE_PATH, HTTPS_PORT, true);
        Self::new(Box::new(source))
    }

    /// Le corps de la réponse ; la lecture s'arrête dès qu'il dépasse la taille permise.
    fn read_body(&self) -> Result<Vec<u8>, String> {
        let mut body = Vec::new();
        let mut is_too_big = false;
        self.source
            .fetch(&mut |chunk| {
                is_too_big = body.len() + chunk.len() > MAX_BODY_SIZE;
                if !is_too_big {
                    body.extend_from_slice(chunk);
                }
                !is_too_big
            })
            .map_err(|error| format!("{error:?}"))?;
        if is_too_big {
            return Err("réponse trop grosse".to_string());
        }
        Ok(body)
    }

    fn read_version(&self) -> Result<AppVersion, String> {
        let release: Release =
            serde_json::from_slice(&self.read_body()?).map_err(|error| error.to_string())?;
        AppVersion::parse(&release.tag_name)
            .ok_or_else(|| "numéro de version illisible".to_string())
    }
}

impl ReleaseSource for GithubRelease {
    fn latest_version(&self) -> Option<AppVersion> {
        // Le détail reste au journal : le créateur n'a qu'un message simple, et seulement s'il a demandé.
        self.read_version()
            .inspect_err(|reason| eprintln!("vérification des mises à jour impossible : {reason}"))
            .ok()
    }
}
