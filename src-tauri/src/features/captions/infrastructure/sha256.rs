// Empreinte SHA-256 par CNG (BCrypt), l'API de chiffrement de Windows : aucune bibliothèque de plus.
// Sert à vérifier que le modèle téléchargé est bien celui attendu, bloc après bloc.

use std::fmt::Write;
use std::ptr;

use windows::Win32::Security::Cryptography::{
    BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE, BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS,
    BCRYPT_SHA256_ALGORITHM, BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash,
    BCryptFinishHash, BCryptHashData, BCryptOpenAlgorithmProvider,
};
use windows::core::PCWSTR;

/// Un SHA-256 fait 32 octets.
const DIGEST_LEN: usize = 32;

/// CNG a refusé une étape du calcul (très rare : le détail n'aide pas le créateur).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashError;

/// Un calcul d'empreinte en cours : on y verse les blocs reçus, puis on lit le résultat.
pub struct Sha256 {
    algorithm: BCRYPT_ALG_HANDLE,
    hash: BCRYPT_HASH_HANDLE,
}

impl Sha256 {
    pub fn new() -> Result<Self, HashError> {
        let mut algorithm = BCRYPT_ALG_HANDLE(ptr::null_mut());
        // SAFETY : `algorithm` est une poignée vide que CNG remplit ; l'algorithme est un littéral.
        let opened = unsafe {
            BCryptOpenAlgorithmProvider(
                &mut algorithm,
                BCRYPT_SHA256_ALGORITHM,
                PCWSTR::null(),
                BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
            )
        };
        if opened.is_err() {
            return Err(HashError);
        }
        // Posée tout de suite : si la suite échoue, `Drop` ferme déjà l'algorithme.
        let mut this = Self {
            algorithm,
            hash: BCRYPT_HASH_HANDLE(ptr::null_mut()),
        };
        // SAFETY : CNG alloue lui-même l'objet de calcul (aucun tampon donné) et remplit la poignée.
        let created = unsafe { BCryptCreateHash(this.algorithm, &mut this.hash, None, None, 0) };
        if created.is_err() {
            return Err(HashError);
        }
        Ok(this)
    }

    /// Ajoute un bloc d'octets au calcul.
    pub fn update(&mut self, bytes: &[u8]) -> Result<(), HashError> {
        // SAFETY : la poignée vient de `BCryptCreateHash` ; `bytes` est valide pendant l'appel.
        let hashed = unsafe { BCryptHashData(self.hash, bytes, 0) };
        if hashed.is_ok() {
            Ok(())
        } else {
            Err(HashError)
        }
    }

    /// L'empreinte, en 64 chiffres hexadécimaux minuscules.
    pub fn finish_hex(self) -> Result<String, HashError> {
        let mut digest = [0u8; DIGEST_LEN];
        // SAFETY : la poignée est valide ; le tampon fait exactement la taille d'un SHA-256.
        let finished = unsafe { BCryptFinishHash(self.hash, &mut digest, 0) };
        if finished.is_err() {
            return Err(HashError);
        }
        Ok(digest.iter().fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        }))
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        // SAFETY : chaque poignée, si elle a été créée, n'est fermée qu'ici, une seule fois.
        unsafe {
            if !self.hash.0.is_null() {
                let _ = BCryptDestroyHash(self.hash);
            }
            let _ = BCryptCloseAlgorithmProvider(self.algorithm, 0);
        }
    }
}
