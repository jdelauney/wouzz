// Adaptateur de `ModelSource` par WinHTTP, le client HTTP de Windows (déjà dans le crate `windows`) :
// une requête GET sur une adresse fixe du code, lue par blocs. WinHTTP suit seul les redirections
// (Hugging Face renvoie vers son réseau de distribution) et prend le proxy du système.

use std::ffi::c_void;
use std::ptr;

use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::model_download::{ModelSource, SourceError};
use crate::features::captions::MODEL_FILE_NAME;

/// Le dépôt public des modèles de whisper.cpp : adresse fixe, jamais construite avec une saisie.
const OFFICIAL_HOST: &str = "huggingface.co";
const OFFICIAL_FOLDER: &str = "/ggerganov/whisper.cpp/resolve/main/";
const HTTPS_PORT: u16 = 443;
const HTTP_OK: u32 = 200;
/// Taille d'un bloc lu à la fois.
const CHUNK_SIZE: usize = 64 * 1024;
/// Délais en millisecondes : résolution du nom, connexion, envoi, réception d'un bloc.
const RESOLVE_TIMEOUT_MS: i32 = 10_000;
const CONNECT_TIMEOUT_MS: i32 = 10_000;
const SEND_TIMEOUT_MS: i32 = 30_000;
const RECEIVE_TIMEOUT_MS: i32 = 30_000;

pub struct WinHttpSource {
    host: String,
    path: String,
    port: u16,
    is_secure: bool,
}

impl WinHttpSource {
    /// `is_secure` faux sert seulement aux tests, contre un serveur local.
    pub fn new(host: &str, path: &str, port: u16, is_secure: bool) -> Self {
        Self {
            host: host.to_string(),
            path: path.to_string(),
            port,
            is_secure,
        }
    }

    /// Le modèle officiel, en HTTPS.
    pub fn official() -> Self {
        let path = format!("{OFFICIAL_FOLDER}{MODEL_FILE_NAME}");
        Self::new(OFFICIAL_HOST, &path, HTTPS_PORT, true)
    }

    /// Envoie la requête et attend l'en-tête de la réponse. Tout échec ici : pas de connexion.
    fn send(&self) -> Result<Request, SourceError> {
        let (session, connection) = self.connect()?;
        // SAFETY : chaque appel reçoit des poignées valides, tenues par `Request` qui les ferme
        // dans le bon ordre ; les chaînes sont des `HSTRING` vivantes pendant l'appel.
        unsafe {
            let flags = if self.is_secure {
                WINHTTP_FLAG_SECURE
            } else {
                WINHTTP_OPEN_REQUEST_FLAGS(0)
            };
            let handle = Handle::open(WinHttpOpenRequest(
                connection.0,
                w!("GET"),
                &HSTRING::from(self.path.as_str()),
                PCWSTR::null(),
                PCWSTR::null(),
                ptr::null(),
                flags,
            ))?;
            WinHttpSendRequest(handle.0, None, None, 0, 0, 0).map_err(|_| SourceError::Offline)?;
            WinHttpReceiveResponse(handle.0, ptr::null_mut()).map_err(|_| SourceError::Offline)?;
            Ok(Request {
                handle,
                _connection: connection,
                _session: session,
            })
        }
    }

    /// Ouvre la session WinHTTP (délais posés) et la connexion au serveur : (session, connexion).
    fn connect(&self) -> Result<(Handle, Handle), SourceError> {
        // SAFETY : chaque poignée rendue est valide et tenue par l'appelant ; la chaîne est un
        // `HSTRING` vivant pendant l'appel.
        unsafe {
            let session = Handle::open(WinHttpOpen(
                w!("Wouzz"),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            ))?;
            WinHttpSetTimeouts(
                session.0,
                RESOLVE_TIMEOUT_MS,
                CONNECT_TIMEOUT_MS,
                SEND_TIMEOUT_MS,
                RECEIVE_TIMEOUT_MS,
            )
            .map_err(|_| SourceError::Offline)?;
            let connection = Handle::open(WinHttpConnect(
                session.0,
                &HSTRING::from(self.host.as_str()),
                self.port,
                0,
            ))?;
            Ok((session, connection))
        }
    }
}

impl ModelSource for WinHttpSource {
    fn fetch(&self, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), SourceError> {
        let request = self.send()?;
        if request.status() != Some(HTTP_OK) {
            return Err(SourceError::Unavailable);
        }
        request.read_all(sink)
    }
}

/// Une poignée WinHTTP, fermée quand elle sort de portée.
struct Handle(*mut c_void);

impl Handle {
    /// WinHTTP rend une poignée nulle en cas d'échec.
    fn open(raw: *mut c_void) -> Result<Self, SourceError> {
        if raw.is_null() {
            Err(SourceError::Offline)
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY : la poignée est valide et n'est fermée qu'ici, une seule fois.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// La requête et ce dont elle dépend. Les champs se ferment dans l'ordre : requête, connexion, session.
struct Request {
    handle: Handle,
    _connection: Handle,
    _session: Handle,
}

impl Request {
    /// Le code HTTP de la réponse (200 : le fichier arrive).
    fn status(&self) -> Option<u32> {
        let mut status = 0u32;
        let mut length = size_of::<u32>() as u32;
        // SAFETY : `status` et `length` vivent pendant l'appel et ont la taille d'un nombre de 32 bits,
        // comme le demande `WINHTTP_QUERY_FLAG_NUMBER`.
        let queried = unsafe {
            WinHttpQueryHeaders(
                self.handle.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(ptr::from_mut(&mut status).cast()),
                &mut length,
                ptr::null_mut(),
            )
        };
        queried.ok().map(|()| status)
    }

    /// Lit le corps bloc par bloc ; une coupure en route est « interrompu ».
    fn read_all(&self, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), SourceError> {
        let mut buffer = vec![0u8; CHUNK_SIZE];
        loop {
            let mut read = 0u32;
            // SAFETY : le tampon vit pendant l'appel et fait `CHUNK_SIZE` octets, la taille demandée.
            unsafe {
                WinHttpReadData(
                    self.handle.0,
                    buffer.as_mut_ptr().cast(),
                    CHUNK_SIZE as u32,
                    &mut read,
                )
            }
            .map_err(|_| SourceError::Interrupted)?;
            if read == 0 {
                return Ok(());
            }
            if !sink(&buffer[..read as usize]) {
                return Ok(());
            }
        }
    }
}
