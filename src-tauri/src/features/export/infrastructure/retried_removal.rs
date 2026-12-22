// Effacer ce qu'un autre programme tient peut-être encore : un `ffmpeg` qu'on vient d'arrêter ou un
// antivirus relâche ses fichiers avec un léger retard. Sert au fichier de travail et aux journaux.

use std::io;
use std::thread;
use std::time::Duration;

const ATTEMPTS: u32 = 50;
const WAIT: Duration = Duration::from_millis(100);

/// Répète `remove` jusqu'à sa réussite, 5 s au plus. Déjà absent : réussi aussi.
pub(super) fn remove_retrying(mut remove: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match remove() {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(_) if attempt < ATTEMPTS => thread::sleep(WAIT),
            outcome => return outcome,
        }
        attempt += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_file_is_tried_again_and_a_missing_one_is_done() {
        let mut calls = 0;
        let held_twice = remove_retrying(|| {
            calls += 1;
            if calls < 3 {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(())
        });
        assert!(held_twice.is_ok());
        assert_eq!(calls, 3);
        assert!(remove_retrying(|| Err(io::ErrorKind::NotFound.into())).is_ok());
    }
}
