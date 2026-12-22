// Ce qu'on dit à `ffmpeg` pour un export, et ce qu'on lit de lui : la liste de ses arguments, la durée
// de la vidéo qu'il annonce et l'avancement de `-progress`. Règle pure : rien n'est lancé ici.

use std::ffi::OsString;
use std::path::Path;

use super::export_profile::ExportProfile;

/// `yuv420p` exige des dimensions paires : une ligne ou une colonne de trop est retirée par
/// réduction, jamais ajoutée.
const EVEN_SIZE_FILTER: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
const MICROSECONDS_PER_SECOND: f64 = 1_000_000.0;

/// Les arguments d'un export de `source` vers `work_file`, un par un : aucun interpréteur de commandes
/// ne les relit. `-n` : un fichier existant n'est jamais écrasé. Le format est dit (`-f mp4`), la
/// sortie finissant par `.part`.
pub fn export_arguments(profile: &ExportProfile, source: &Path, work_file: &Path) -> Vec<OsString> {
    let mut arguments = owned(&[
        "-hide_banner",
        "-nostats",
        "-progress",
        "pipe:1",
        "-n",
        "-i",
    ]);
    arguments.push(source.into());
    // La première image, et le son s'il y en a un (`?` : une vidéo sans son s'exporte aussi).
    arguments.extend(owned(&["-map", "0:v:0", "-map", "0:a:0?", "-vf"]));
    arguments.push(scale_filter(profile).into());
    arguments.extend(owned(profile.video_arguments));
    arguments.extend(owned(profile.audio_arguments));
    arguments.extend(owned(&["-movflags", "+faststart", "-f", "mp4"]));
    arguments.push(work_file.into());
    arguments
}

/// La réduction à la définition du profil : proportions gardées, dimensions paires, jamais
/// d'agrandissement (la boîte visée est bornée par la taille de la vidéo). `setsar=1` garde des pixels
/// carrés malgré l'arrondi.
fn scale_filter(profile: &ExportProfile) -> String {
    let Some(limit) = profile.frame_limit else {
        return EVEN_SIZE_FILTER.to_string();
    };
    let (long, short) = (limit.long_side, limit.short_side);
    format!(
        "scale=w='min(iw,if(gte(iw,ih),{long},{short}))':h='min(ih,if(gte(iw,ih),{short},{long}))'\
         :force_original_aspect_ratio=decrease:force_divisible_by=2,setsar=1"
    )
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
}
