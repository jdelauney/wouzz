// L'export sous une limite de poids : la vidéo est mesurée, puis encodée en deux passes. Le fichier de
// travail est pesé avant d'être publié ; trop lourd, seule la seconde passe est refaite, plus légère,
// trois essais au plus. `-fs` n'est pas employé : il coupe la vidéo.

use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, Ordering};

use super::encode_run::{Run, run_ffmpeg};
use super::export_error::ExportError;
use super::output_check::{check_output, diagnose, read_packets};
use super::pass_logs::PassFolder;
use super::retried_removal::remove_retrying;
use crate::features::export::domain::ffmpeg_arguments::{Pass, pass_arguments};
use crate::features::export::domain::profile_settings::ExportRecipe;
use crate::features::export::domain::weight_limit::{
    BitratePlan, LimitRefusal, SourceMeasure, WeightLimit,
};

const MAX_ATTEMPTS: u32 = 3;
/// La première passe occupe la moitié de l'avancement annoncé.
const HALF: u8 = 50;
/// Les numéros des pistes dans la lecture des paquets.
const IMAGE_STREAM: u32 = 0;
const SOUND_STREAM: u32 = 1;

/// Ce qu'il faut encoder, et où.
pub(super) struct LimitedExport<'a> {
    pub ffmpeg: &'a Path,
    pub video: &'a Path,
    pub part: &'a Path,
    pub recipe: &'a ExportRecipe,
    pub passes_root: &'a Path,
    pub cancel: &'a AtomicBool,
}

/// Le débit à viser pour tenir sous `limit`, décidé avant d'encoder : la vidéo est mesurée.
pub(super) fn limit_plan(
    ffmpeg: &Path,
    video: &Path,
    recipe: &ExportRecipe,
    limit: WeightLimit,
    cancel: &AtomicBool,
) -> Result<BitratePlan, ExportError> {
    let Some(packets) = read_packets(ffmpeg, video, cancel) else {
        if cancel.load(Ordering::Relaxed) {
            return Err(ExportError::Cancelled);
        }
        let unread = Err(io::Error::other("vidéo illisible"));
        return Err(diagnose(video, unread));
    };
    let source = SourceMeasure {
        duration_us: packets.end_us().unwrap_or(0),
        video_bytes: packets.stream_bytes(IMAGE_STREAM),
        audio_bytes: packets.stream_bytes(SOUND_STREAM),
    };
    let sound = recipe.sound_bits_per_second();
    limit
        .plan(source, sound, recipe.frame_limit)
        .map_err(|refusal| match refusal {
            LimitRefusal::UnknownDuration => ExportError::UnknownDuration,
            LimitRefusal::TooLow => ExportError::LimitTooLow,
        })
}

impl LimitedExport<'_> {
    /// Écrit le fichier de travail selon `plan`. `progress` ne recule pas d'un essai à l'autre.
    pub fn encode(
        &self,
        plan: BitratePlan,
        progress: &mut dyn FnMut(u8),
    ) -> Result<(), ExportError> {
        // Effacé en sortant, réussite, échec et annulation comprises.
        let passes = PassFolder::create(self.passes_root).map_err(|error| {
            eprintln!("export : dossier des passes : {error}");
            ExportError::Failed
        })?;
        self.first_pass(plan, passes.path(), progress)?;
        progress(HALF);
        self.second_passes(plan, passes.path(), progress)
    }

    /// Ne garde que les statistiques de l'image.
    fn first_pass(
        &self,
        plan: BitratePlan,
        passes: &Path,
        progress: &mut dyn FnMut(u8),
    ) -> Result<(), ExportError> {
        let run = Run {
            arguments: pass_arguments(self.recipe, plan.video_bps, self.video, Pass::First),
            folder: Some(passes),
            work_file: None,
        };
        let mut halved = |percent: u8| progress(percent / 2);
        let finished = run_ffmpeg(self.ffmpeg, &run, self.cancel, &mut halved)?;
        if finished.status.as_ref().is_ok_and(ExitStatus::success) {
            return Ok(());
        }
        Err(diagnose(self.video, finished.status))
    }

    /// Les essais : chacun écrit le fichier, le relit et le pèse.
    fn second_passes(
        &self,
        mut plan: BitratePlan,
        passes: &Path,
        progress: &mut dyn FnMut(u8),
    ) -> Result<(), ExportError> {
        for attempt in 1..=MAX_ATTEMPTS {
            let bytes = self.second_pass(plan, passes, progress)?;
            eprintln!(
                "export : essai {attempt} à {} bit/s : {bytes} octets",
                plan.video_bps
            );
            if plan.fits(bytes) {
                return Ok(());
            }
            // `ffmpeg` n'écrase pas : l'essai trop lourd est retiré avant le suivant.
            remove_retrying(|| fs::remove_file(self.part)).map_err(|error| {
                eprintln!("export : essai trop lourd non effacé : {error}");
                ExportError::CannotWrite
            })?;
            plan = plan.lighter(bytes);
        }
        Err(ExportError::OverLimit)
    }

    /// Rend le poids du fichier de travail.
    fn second_pass(
        &self,
        plan: BitratePlan,
        passes: &Path,
        progress: &mut dyn FnMut(u8),
    ) -> Result<u64, ExportError> {
        let pass = Pass::Second {
            work_file: self.part,
        };
        let run = Run {
            arguments: pass_arguments(self.recipe, plan.video_bps, self.video, pass),
            folder: Some(passes),
            work_file: Some(self.part),
        };
        let mut upper = |percent: u8| progress(HALF + percent / 2);
        let finished = run_ffmpeg(self.ffmpeg, &run, self.cancel, &mut upper)?;
        check_output(self.ffmpeg, self.video, self.part, finished, self.cancel)?;
        fs::metadata(self.part)
            .map(|data| data.len())
            .map_err(|error| {
                eprintln!("export : fichier de travail non pesé : {error}");
                ExportError::Failed
            })
    }
}
