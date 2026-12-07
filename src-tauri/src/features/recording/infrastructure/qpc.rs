// L'heure du compteur de performance de Windows (QPC), en pas de 100 ns : la même ligne de temps
// que les images de la capture et les paquets de son. La pause et la reprise s'y datent, pour que
// l'horloge commune sache quelles images et quels paquets tombent dans la pause.

use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

use crate::features::recording::domain::av_clock::TICKS_PER_SECOND;

/// L'instant présent sur la ligne de temps de la capture ; 0 si Windows ne répond pas (jamais en pratique).
pub fn now_ticks() -> i64 {
    let (mut counter, mut frequency) = (0i64, 0i64);
    // SAFETY : deux entiers locaux, écrits par Windows pendant l'appel seulement.
    let read = unsafe {
        QueryPerformanceCounter(&mut counter)
            .and_then(|()| QueryPerformanceFrequency(&mut frequency))
    };
    if read.is_err() || frequency <= 0 {
        return 0;
    }
    (i128::from(counter) * i128::from(TICKS_PER_SECOND) / i128::from(frequency)) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_only_moves_forward() {
        let first = now_ticks();
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(now_ticks() > first);
    }
}
