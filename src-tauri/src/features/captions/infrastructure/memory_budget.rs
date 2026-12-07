// Frein de mémoire du réencodage. L'encodeur de `windows-capture` met chaque image dans une file sans
// limite, et le décodage va plus vite que l'encodage : sans frein, une vidéo de 8 minutes remplirait la
// mémoire d'images en attente (8 Mo chacune). La file ne se mesure pas, mais la mémoire du processus
// oui : le décodage attend quand elle a grandi de plus de `ROOM_BYTES` depuis le début.

use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;

/// Mémoire que le réencodage peut ajouter : environ 120 images en attente, soit quatre secondes.
const ROOM_BYTES: usize = 1 << 30;
const POLL: Duration = Duration::from_millis(20);
/// Un encodeur qui n'avance plus pendant ce temps est considéré comme bloqué.
const STUCK_AFTER: Duration = Duration::from_secs(60);

pub struct MemoryBudget {
    baseline: usize,
}

impl MemoryBudget {
    pub fn start() -> Self {
        Self {
            baseline: committed_bytes().unwrap_or(0),
        }
    }

    /// Rend vrai dès qu'il reste de la place ; faux si l'attente dépasse `STUCK_AFTER`. Mémoire non
    /// mesurable : pas de frein.
    pub fn wait_for_room(&self) -> bool {
        let started = Instant::now();
        while self.is_full() {
            if started.elapsed() > STUCK_AFTER {
                return false;
            }
            thread::sleep(POLL);
        }
        true
    }

    fn is_full(&self) -> bool {
        committed_bytes().is_some_and(|used| used.saturating_sub(self.baseline) > ROOM_BYTES)
    }
}

/// La mémoire que le processus a réservée (pagefile usage), en octets.
fn committed_bytes() -> Option<usize> {
    let mut counters = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY : `counters` vit pendant l'appel et `size` est sa taille ; le processus courant est valide.
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) }.ok()?;
    Some(counters.PagefileUsage)
}
