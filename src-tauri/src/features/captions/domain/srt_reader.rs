// Lecture d'un fichier `.srt` tel qu'il est sur le disque : le créateur a pu le corriger au Bloc-notes
// (UTF-8 avec ou sans BOM, UTF-16, fins de ligne Windows ou Unix, numéros absents ou faux). Domaine
// pur : le texte arrive déjà lu, rien ici ne touche au disque.
//
// Tolérance (spec US-013) : on reprend ce qui se lit et on ignore le reste. Un bloc sans ligne de
// temps valide, ou dont la fin ne suit pas le début, est écarté ; les répliques sont rendues dans
// l'ordre du temps, quel que soit l'ordre du fichier.

use super::caption_cues::Cue;

const TIMING_SEPARATOR: &str = "-->";
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
const UTF16_LE_BOM: [u8; 2] = [0xFF, 0xFE];
const UTF16_BE_BOM: [u8; 2] = [0xFE, 0xFF];

/// Les répliques d'un `.srt`, triées par début.
pub struct SrtReader;

impl SrtReader {
    /// Décode les octets du fichier (BOM reconnu) puis lit les répliques.
    pub fn read_bytes(bytes: &[u8]) -> Vec<Cue> {
        Self::read_text(&decode(bytes))
    }

    /// Lit les répliques d'un texte `.srt`. Vide si rien ne se lit.
    pub fn read_text(text: &str) -> Vec<Cue> {
        let mut cues: Vec<Cue> = blocks_of(text)
            .iter()
            .filter_map(|block| cue_of_block(block))
            .collect();
        cues.sort_by_key(|cue| cue.start_ms);
        cues
    }
}

/// Les blocs séparés par une ligne vide (ou ne contenant que des espaces), `\r\n` ou `\n`.
fn blocks_of(text: &str) -> Vec<Vec<&str>> {
    let mut blocks: Vec<Vec<&str>> = vec![Vec::new()];
    for line in text.lines().map(str::trim) {
        match (line.is_empty(), blocks.last_mut()) {
            (true, Some(last)) if !last.is_empty() => blocks.push(Vec::new()),
            (false, Some(last)) => last.push(line),
            _ => {}
        }
    }
    blocks
}

/// La réplique active à cet instant (début compris, fin exclue) : son rang dans `cues`, triées.
pub fn cue_index_at(cues: &[Cue], milliseconds: i64) -> Option<usize> {
    let started = cues.partition_point(|cue| cue.start_ms <= milliseconds);
    let index = started.checked_sub(1)?;
    (milliseconds < cues[index].end_ms).then_some(index)
}

/// UTF-8 (avec ou sans BOM) ou UTF-16 (BOM obligatoire). Un octet illisible devient « � » : le reste
/// de la réplique s'affiche quand même.
fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&UTF16_LE_BOM) {
        return decode_utf16(rest, u16::from_le_bytes);
    }
    if let Some(rest) = bytes.strip_prefix(&UTF16_BE_BOM) {
        return decode_utf16(rest, u16::from_be_bytes);
    }
    let rest = bytes.strip_prefix(&UTF8_BOM).unwrap_or(bytes);
    String::from_utf8_lossy(rest).into_owned()
}

fn decode_utf16(bytes: &[u8], unit_of: fn([u8; 2]) -> u16) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| unit_of(*pair))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Un bloc : un numéro facultatif, la ligne de temps, puis une ou plusieurs lignes de texte.
fn cue_of_block(block: &[&str]) -> Option<Cue> {
    let mut lines = block.iter().copied();
    let first = lines.next()?;
    // Numéro absent : la première ligne est déjà la ligne de temps.
    let timing = if first.contains(TIMING_SEPARATOR) {
        first
    } else {
        lines.next()?
    };
    let (start_ms, end_ms) = parse_timing(timing)?;
    let text: Vec<String> = lines.map(str::to_string).collect();
    (end_ms > start_ms && !text.is_empty()).then_some(Cue {
        start_ms,
        end_ms,
        lines: text,
    })
}

/// `HH:MM:SS,mmm --> HH:MM:SS,mmm` (le point remplace parfois la virgule ; des réglages de position
/// peuvent suivre le second temps).
fn parse_timing(line: &str) -> Option<(i64, i64)> {
    let (start, rest) = line.split_once(TIMING_SEPARATOR)?;
    let end = rest.split_whitespace().next()?;
    Some((parse_timestamp(start.trim())?, parse_timestamp(end)?))
}

fn parse_timestamp(text: &str) -> Option<i64> {
    let (clock, millis) = text.split_once([',', '.'])?;
    let mut parts = clock.split(':').map(|part| part.trim().parse::<i64>());
    let (hours, minutes, seconds) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if parts.next().is_some() {
        return None;
    }
    let millis = millis
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value < 1_000)?;
    Some(((hours * 60 + minutes) * 60 + seconds) * 1_000 + millis)
}
