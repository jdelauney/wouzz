// Ce qu'on dit à `ffmpeg` pour un export, et ce qu'on lit de lui : la liste de ses arguments, la durée
// de la vidéo qu'il annonce et l'avancement de `-progress`. Règle pure : rien n'est lancé ici.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;

use super::export_profile::FrameLimit;
use super::profile_settings::ExportRecipe;

/// `yuv420p` exige des dimensions paires : une ligne ou une colonne de trop est retirée par
/// réduction, jamais ajoutée.
const EVEN_SIZE_FILTER: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
const MICROSECONDS_PER_SECOND: f64 = 1_000_000.0;
const SMALLEST_TOLERANCE_US: i64 = 100_000;
const LARGEST_TOLERANCE_US: i64 = 500_000;

/// Le début du nom des journaux de passe, relatif au dossier où travaille `ffmpeg`.
const PASS_LOG_PREFIX: &str = "passe";
/// La première passe ne garde aucun fichier : sa sortie est le périphérique nul de Windows.
const NO_OUTPUT: &str = "NUL";

/// Les arguments d'un export de `source` vers `work_file`, un par un : aucun interpréteur de commandes
/// ne les relit. `-n` : un fichier existant n'est jamais écrasé. Le format est dit (`-f mp4`), la
/// sortie finissant par `.part`.
pub fn export_arguments(recipe: &ExportRecipe, source: &Path, work_file: &Path) -> Vec<OsString> {
    let mut arguments = input_arguments("-n", source);
    // La première image, et le son s'il y en a un (`?` : une vidéo sans son s'exporte aussi).
    arguments.extend(owned(&["-map", "0:v:0", "-map", "0:a:0?"]));
    arguments.extend(image_arguments(recipe));
    arguments.extend(["-crf".into(), recipe.crf.to_string().into()]);
    arguments.extend(output_arguments(recipe, work_file));
    arguments
}

/// L'une des deux passes d'un export limité en poids.
#[derive(Clone, Copy, Debug)]
pub enum Pass<'a> {
    /// Mesure l'image : sans son, sans fichier gardé.
    First,
    Second {
        work_file: &'a Path,
    },
}

/// Les arguments d'une passe : ceux de l'export, où le débit visé remplace `-crf`. Les deux passes
/// sortent en MP4, pour compter les mêmes images.
pub fn pass_arguments(
    recipe: &ExportRecipe,
    video_bps: u64,
    source: &Path,
    pass: Pass,
) -> Vec<OsString> {
    let (overwrite, number) = match pass {
        // Le périphérique nul « existe » toujours.
        Pass::First => ("-y", "1"),
        Pass::Second { .. } => ("-n", "2"),
    };
    let mut arguments = input_arguments(overwrite, source);
    arguments.extend(owned(&["-map", "0:v:0"]));
    if let Pass::Second { .. } = pass {
        arguments.extend(owned(&["-map", "0:a:0?"]));
    }
    arguments.extend(image_arguments(recipe));
    arguments.extend(["-b:v".into(), video_bps.to_string().into()]);
    arguments.extend(owned(&["-pass", number, "-passlogfile", PASS_LOG_PREFIX]));
    match pass {
        Pass::First => arguments.extend(owned(&["-an", "-f", "mp4", NO_OUTPUT])),
        Pass::Second { work_file } => arguments.extend(output_arguments(recipe, work_file)),
    }
    arguments
}

fn input_arguments(overwrite: &str, source: &Path) -> Vec<OsString> {
    let mut arguments = owned(&[
        "-hide_banner",
        "-nostats",
        "-progress",
        "pipe:1",
        overwrite,
        "-i",
    ]);
    arguments.push(source.into());
    arguments
}

fn image_arguments(recipe: &ExportRecipe) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec!["-vf".into()];
    arguments.push(scale_filter(recipe.frame_limit).into());
    arguments.extend(owned(recipe.encoder_arguments));
    arguments
}

fn output_arguments(recipe: &ExportRecipe, work_file: &Path) -> Vec<OsString> {
    let mut arguments = owned(recipe.audio_arguments);
    arguments.extend(owned(&["-movflags", "+faststart", "-f", "mp4"]));
    arguments.push(work_file.into());
    arguments
}

/// La réduction à la définition du profil : proportions gardées, dimensions paires, jamais
/// d'agrandissement (la boîte visée est bornée par la taille de la vidéo). `setsar=1` garde des pixels
/// carrés malgré l'arrondi.
fn scale_filter(frame_limit: Option<FrameLimit>) -> String {
    let Some(limit) = frame_limit else {
        return EVEN_SIZE_FILTER.to_string();
    };
    let (long, short) = (limit.long_side, limit.short_side);
    format!(
        "scale=w='min(iw,if(gte(iw,ih),{long},{short}))':h='min(ih,if(gte(iw,ih),{short},{long}))'\
         :force_original_aspect_ratio=decrease:force_divisible_by=2,setsar=1"
    )
}

/// Lit les paquets des pistes exportées sans les décoder, une ligne par paquet sur la sortie
/// (`framecrc`) : la seule durée qui trahit un fichier coupé, l'en-tête annonçant toujours la durée
/// prévue.
pub fn packet_arguments(file: &Path) -> Vec<OsString> {
    let mut arguments = owned(&["-hide_banner", "-nostats", "-v", "error", "-i"]);
    arguments.push(file.into());
    arguments.extend(owned(&["-map", "0:v:0", "-map", "0:a:0?", "-c", "copy"]));
    arguments.extend(owned(&["-f", "framecrc", "pipe:1"]));
    arguments
}

/// Jusqu'où vont les paquets lus dans la sortie `framecrc` : `#tb <piste>: num/den` donne l'unité d'une
/// piste, puis `piste, dts, pts, durée, taille, crc` un paquet.
#[derive(Default)]
pub struct PacketEnd {
    /// Microsecondes par unité de temps, par numéro de piste.
    units: HashMap<u32, f64>,
    end_us: Option<i64>,
    /// Octets des paquets, par numéro de piste.
    bytes: HashMap<u32, u64>,
}

impl PacketEnd {
    pub fn read(&mut self, line: &str) {
        match line.strip_prefix("#tb ") {
            Some(time_base) => self.read_unit(time_base),
            None => self.read_packet(line),
        }
    }

    /// La fin du dernier paquet, en microsecondes ; `None` si aucun paquet n'a été lu.
    pub fn end_us(&self) -> Option<i64> {
        self.end_us
    }

    /// Ce que pèsent les paquets d'une piste ; 0 si elle n'existe pas.
    pub fn stream_bytes(&self, stream: u32) -> u64 {
        self.bytes.get(&stream).copied().unwrap_or(0)
    }

    fn read_unit(&mut self, time_base: &str) {
        let unit = time_base.split_once(':').and_then(|(stream, fraction)| {
            let (num, den) = fraction.trim().split_once('/')?;
            let (num, den): (f64, f64) = (num.parse().ok()?, den.parse().ok()?);
            Some((stream.parse().ok()?, num / den * MICROSECONDS_PER_SECOND))
        });
        if let Some((stream, unit)) = unit {
            self.units.insert(stream, unit);
        }
    }

    fn read_packet(&mut self, line: &str) {
        let mut fields = line.split(',').map(str::trim);
        let stream = fields.next().and_then(|field| field.parse::<u32>().ok());
        let pts = fields.nth(1).and_then(|field| field.parse::<i64>().ok());
        let duration = fields.next().and_then(|field| field.parse::<i64>().ok());
        let (Some(stream), Some(pts), Some(duration)) = (stream, pts, duration) else {
            return;
        };
        if let Some(size) = fields.next().and_then(|field| field.parse::<u64>().ok()) {
            *self.bytes.entry(stream).or_default() += size;
        }
        if let Some(unit) = self.units.get(&stream) {
            let end = (pts.saturating_add(duration) as f64 * unit) as i64;
            self.end_us = self.end_us.max(Some(end));
        }
    }
}

/// L'export va-t-il au bout de la vidéo ? Ses arrondis (cadence, amorce du son) retirent au plus
/// quelques dizaines de millisecondes : on en tolère 500, ramenées au quart d'une vidéo très courte
/// (sans descendre sous 100) pour qu'un fichier presque vide ne passe pas. Durée de la source inconnue
/// (0) : il suffit que des paquets aient été lus.
pub fn is_complete(end_us: Option<i64>, source_duration_us: i64) -> bool {
    let Some(end_us) = end_us.filter(|end| *end > 0) else {
        return false;
    };
    let tolerance = (source_duration_us / 4).clamp(SMALLEST_TOLERANCE_US, LARGEST_TOLERANCE_US);
    source_duration_us <= 0 || end_us >= source_duration_us - tolerance
}

fn owned(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

/// La durée d'une ligne `Duration: 00:04:12.03, start: …`, en microsecondes ; `None` pour toute autre
/// ligne et pour `Duration: N/A`.
pub fn parse_duration_us(line: &str) -> Option<i64> {
    let clock = line.trim_start().strip_prefix("Duration: ")?;
    let mut parts = clock.split(',').next()?.split(':');
    let hours: f64 = parts.next()?.trim().parse().ok()?;
    let minutes: f64 = parts.next()?.parse().ok()?;
    let seconds: f64 = parts.next()?.parse().ok()?;
    let total = hours * 3600.0 + minutes * 60.0 + seconds;
    Some((total * MICROSECONDS_PER_SECOND) as i64)
}

/// L'instant écrit d'une ligne `out_time_us=1234` ; `None` pour toute autre ligne et pour `N/A`.
pub fn parse_out_time_us(line: &str) -> Option<i64> {
    line.trim().strip_prefix("out_time_us=")?.parse().ok()
}

/// Où en est l'export (0 à 99) : 100 n'est dit que par la publication du fichier. Durée inconnue : 0.
pub fn percent_of(out_time_us: i64, duration_us: i64) -> u8 {
    if duration_us <= 0 {
        return 0;
    }
    (out_time_us.max(0).saturating_mul(100) / duration_us).min(99) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_and_progress_accept_unknown_values() {
        let line = "  Duration: 00:04:12.50, start: 0.000000, bitrate: 900 kb/s";
        assert_eq!(parse_duration_us(line), Some(252_500_000));
        assert_eq!(parse_duration_us("  Duration: N/A, bitrate: N/A"), None);
        assert_eq!(parse_out_time_us("out_time_us=1500000"), Some(1_500_000));
        assert_eq!(parse_out_time_us("out_time_us=N/A"), None);
        assert_eq!(percent_of(50, 100), 50);
        assert_eq!(percent_of(500, 100), 99);
        assert_eq!(percent_of(-10, 100), 0);
        assert_eq!(percent_of(10, 0), 0);
    }

    #[test]
    fn the_last_packet_of_any_track_gives_the_end() {
        let mut end = PacketEnd::default();
        assert_eq!(end.end_us(), None);
        for line in [
            "#software: Lavf61.7.100",
            "#tb 0: 1/15360",
            "#tb 1: 1/44100",
            "0,      -1024,          0,      512,     4960, 0x3ba85b1c",
            "1,      67584,      67584,     1024,      180, 0xf2dd5fc1",
            "0,      23552,      26112,      512,     1582, 0xb1501ac9, F=0x2",
        ] {
            end.read(line);
        }
        assert_eq!(end.end_us(), Some(1_733_333));
        assert_eq!(
            (
                end.stream_bytes(0),
                end.stream_bytes(1),
                end.stream_bytes(2)
            ),
            (6542, 180, 0)
        );
    }

    #[test]
    fn a_shorter_export_is_incomplete() {
        const MINUTE: i64 = 60_000_000;
        assert!(is_complete(Some(MINUTE - 500_000), MINUTE));
        assert!(!is_complete(Some(MINUTE - 500_001), MINUTE));
        assert!(is_complete(Some(MINUTE + 1_000_000), MINUTE));
        // Très courte : un quart de la durée, puis 100 ms au plus juste.
        assert!(is_complete(Some(900_000), 1_000_000));
        assert!(!is_complete(Some(700_000), 1_000_000));
        assert!(is_complete(Some(100_000), 200_000));
        assert!(!is_complete(Some(50_000), 200_000));
        // Durée inconnue : des paquets suffisent.
        assert!(is_complete(Some(1), 0));
        assert!(!is_complete(None, 0));
        assert!(!is_complete(Some(0), 0));
    }
}
