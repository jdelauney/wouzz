// Adaptateur de `whisper-rs` 0.16.0 (whisper.cpp sur le processeur) : seul endroit qui connaît
// whisper. Il traduit ses segments (centièmes de seconde) en `Segment` du projet (millisecondes).
// Langue fixée au français ; avancement et arrêt passent par les rappels de `FullParams`.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::thread;

use whisper_rs::{
    DtwMode, DtwModelPreset, DtwParameters, FullParams, SamplingStrategy, WhisperContext,
    WhisperContextParameters,
};

use crate::features::captions::domain::caption_cues::{
    Segment, TokenTiming, is_speech, speech_start_ms,
};
use crate::features::captions::{TranscribeError, Transcriber, TranscriptionControl};

/// Langue de la transcription (code de whisper) : le français, seule langue de la première version.
const LANGUAGE: &str = "fr";
/// Un centième de seconde de whisper, en millisecondes.
const CENTISECOND_MS: i64 = 10;
/// En dessous de 0,1 s de voix (16 kHz), whisper refuse l'entrée : rien à transcrire.
const MIN_SAMPLES: usize = 1_600;
/// Fils de calcul au plus : au-delà, whisper.cpp ne va pas plus vite et le PC se fige.
const MAX_THREADS: usize = 8;

pub struct WhisperTranscriber {
    model: PathBuf,
}

impl WhisperTranscriber {
    pub fn new(model: PathBuf) -> Self {
        Self { model }
    }
}

impl Transcriber for WhisperTranscriber {
    fn transcribe(
        &self,
        voice: &[f32],
        control: TranscriptionControl,
    ) -> Result<Vec<Segment>, TranscribeError> {
        if voice.len() < MIN_SAMPLES {
            return Ok(Vec::new());
        }
        let context = WhisperContext::new_with_params(&self.model, context_params())
            .map_err(|error| failed("modèle illisible", &error))?;
        let mut state = context
            .create_state()
            .map_err(|error| failed("état de whisper", &error))?;
        let cancel = control.cancel.clone();
        let full = state.full(french_params(control), voice).map(|_| ());
        settle_full(full, cancel.load(Ordering::Relaxed), |error| {
            failed("transcription", error)
        })?;
        Ok(state
            .as_iter()
            .filter_map(|segment| to_segment(&segment))
            .collect())
    }
}

/// Le résultat de `state.full`. Annulée, la transcription est « annulée » même si whisper a rendu une
/// erreur (son arrêt passe par là) : l'erreur n'est alors ni journalisée ni rendue comme un échec.
fn settle_full<E>(
    full: Result<(), E>,
    cancelled: bool,
    on_error: impl FnOnce(&E) -> TranscribeError,
) -> Result<(), TranscribeError> {
    if cancelled {
        return Err(TranscribeError::Cancelled);
    }
    full.map_err(|error| on_error(&error))
}

/// Calage mot par mot (DTW) du modèle « small » (le seul modèle de Wouzz) : sans lui, whisper ne date
/// ses segments que sur une grille de 1 à 2 s et les débuts de répliques dérivent de plusieurs secondes.
fn context_params() -> WhisperContextParameters<'static> {
    let mut params = WhisperContextParameters::default();
    params.dtw_parameters(DtwParameters {
        mode: DtwMode::ModelPreset {
            model_preset: DtwModelPreset::Small,
        },
        ..DtwParameters::default()
    });
    params
}

/// Les réglages : glouton (le plus rapide), français, rien d'imprimé, avancement et arrêt branchés.
fn french_params(control: TranscriptionControl) -> FullParams<'static, 'static> {
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some(LANGUAGE));
    params.set_translate(false);
    params.set_n_threads(thread_count());
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    // Nécessaire pour que whisper remplisse `t_dtw` de chaque jeton.
    params.set_token_timestamps(true);
    let TranscriptionControl {
        cancel,
        mut progress,
    } = control;
    params.set_progress_callback_safe(move |percent: i32| progress(percent));
    // Piège de whisper-rs 0.16.0 : `set_abort_callback_safe` relit sa donnée comme le type EXACT de la
    // fermeture alors qu'il l'a rangée dans un `Box<dyn FnMut>`. Passer ce `Box<dyn FnMut>` comme
    // type de la fermeture rend les deux lectures identiques (sinon, l'arrêt est vu à tort au départ).
    let abort: Box<dyn FnMut() -> bool> = Box::new(move || cancel.load(Ordering::Relaxed));
    params.set_abort_callback_safe(abort);
    params
}

fn thread_count() -> i32 {
    let cores = thread::available_parallelism().map_or(4, usize::from);
    cores.min(MAX_THREADS) as i32
}

/// `None` pour un segment vide ou jugé silencieux par whisper (voir `is_speech`).
fn to_segment(segment: &whisper_rs::WhisperSegment<'_>) -> Option<Segment> {
    let text = segment
        .to_str_lossy()
        .map(|text| text.into_owned())
        .unwrap_or_default();
    if !is_speech(&text, segment.no_speech_probability()) {
        return None;
    }
    let end_ms = segment.end_timestamp() * CENTISECOND_MS;
    let start_ms = speech_start_ms(
        segment.start_timestamp() * CENTISECOND_MS,
        end_ms,
        &token_timings(segment),
    );
    Some(Segment {
        start_ms,
        end_ms,
        text,
    })
}

/// Les jetons du segment avec leur instant DTW (centièmes de seconde de whisper vers millisecondes).
fn token_timings(segment: &whisper_rs::WhisperSegment<'_>) -> Vec<TokenTiming> {
    (0..segment.n_tokens())
        .filter_map(|index| segment.get_token(index))
        .map(|token| TokenTiming {
            text: token
                .to_str_lossy()
                .map(|text| text.into_owned())
                .unwrap_or_default(),
            dtw_ms: token.token_data().t_dtw * CENTISECOND_MS,
        })
        .collect()
}

/// Le détail de whisper va au journal ; l'appelant ne reçoit qu'une erreur du projet.
fn failed(step: &str, error: &whisper_rs::WhisperError) -> TranscribeError {
    eprintln!("sous-titres : {step} ({error})");
    TranscribeError::Failed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_wins_over_a_whisper_error() {
        let result = settle_full::<&str>(Err("arrêt"), true, |_| TranscribeError::Failed);
        assert_eq!(result, Err(TranscribeError::Cancelled));
    }

    #[test]
    fn whisper_error_without_cancel_is_a_failure() {
        let result = settle_full::<&str>(Err("erreur"), false, |_| TranscribeError::Failed);
        assert_eq!(result, Err(TranscribeError::Failed));
    }

    #[test]
    fn finished_transcription_without_cancel_is_ok() {
        assert_eq!(
            settle_full::<&str>(Ok(()), false, |_| TranscribeError::Failed),
            Ok(())
        );
    }
}
