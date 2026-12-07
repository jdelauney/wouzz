// Copie temporaire de la voix du créateur, pour les sous-titres. Elle se place AVANT le mélange avec
// le son du PC (jamais d'audio du PC dans les sous-titres) et APRÈS le recalage de `VoiceFeed` : le
// flux reçu est déjà sur l'horloge commune (`AvClock`), silences et pauses retirées compris, donc la
// position d'un échantillon dans ce fichier EST l'instant dans la vidéo.
// Format du fichier : 16 kHz, mono, 16 bits little-endian, sans en-tête (ce que whisper attend).
// Le fichier vit dans `%TEMP%\Wouzz\` et s'efface après usage (S9 : la voix ne reste pas sur le disque).

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::{AudioSink, MicrophoneError};

/// Fréquence de la copie : celle que whisper attend.
pub const COPY_SAMPLE_RATE: u32 = 16_000;
/// Trames de la voix (48 kHz) résumées en un échantillon de la copie.
const DECIMATION: i32 = (VOICE_SAMPLE_RATE / COPY_SAMPLE_RATE) as i32;
/// Dossier de la copie dans le dossier temporaire de Windows.
const TEMP_SUBFOLDER: &str = "Wouzz";
const COPY_EXTENSION: &str = "pcm";

/// Passe la voix stéréo 48 kHz en mono 16 kHz : moyenne des canaux, puis des trames voisines.
#[derive(Default)]
pub struct VoiceDownsampler {
    sum: i32,
    count: i32,
}

impl VoiceDownsampler {
    /// Ajoute les échantillons entrelacés ; chaque groupe complet de trames donne un échantillon.
    pub fn push(&mut self, stereo: &[i16], out: &mut Vec<i16>) {
        let (frames, _) = stereo.as_chunks::<VOICE_CHANNELS>();
        for frame in frames {
            let channels_sum: i32 = frame.iter().map(|&sample| i32::from(sample)).sum();
            self.sum += channels_sum / VOICE_CHANNELS as i32;
            self.count += 1;
            if self.count == DECIMATION {
                out.push((self.sum / DECIMATION) as i16);
                (self.sum, self.count) = (0, 0);
            }
        }
    }
}

/// Le fichier de la copie, vu de celui qui la lit puis l'efface.
#[derive(Debug)]
pub struct VoiceCopy {
    path: PathBuf,
}

impl VoiceCopy {
    /// Dossier des copies : `%TEMP%\Wouzz`.
    pub fn default_folder() -> PathBuf {
        std::env::temp_dir().join(TEMP_SUBFOLDER)
    }

    /// Crée le fichier vide `<id>.pcm` et rend, avec lui, l'écrivain qui le remplit.
    pub fn create_in(folder: &Path, id: &str) -> io::Result<(Self, VoiceCopyWriter)> {
        fs::create_dir_all(folder)?;
        let path = folder.join(format!("{id}.{COPY_EXTENSION}"));
        let file = BufWriter::new(File::create(&path)?);
        let writer = VoiceCopyWriter {
            file,
            downsampler: VoiceDownsampler::default(),
            converted: Vec::new(),
        };
        Ok((Self { path }, writer))
    }

    /// La voix entière, en flottants entre -1 et 1 (le format de whisper).
    pub fn read_samples(&self) -> io::Result<Vec<f32>> {
        let bytes = fs::read(&self.path)?;
        let (pairs, _) = bytes.as_chunks::<2>();
        Ok(pairs
            .iter()
            .map(|&pair| f32::from(i16::from_le_bytes(pair)) / 32_768.0)
            .collect())
    }

    /// Efface les copies `.pcm` d'un dossier : celles qu'un arrêt brutal de Wouzz a laissées. Les
    /// autres fichiers du dossier ne sont jamais touchés.
    pub fn delete_leftovers(folder: &Path) {
        let Ok(entries) = fs::read_dir(folder) else {
            return;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_copy = path.extension().is_some_and(|ext| ext == COPY_EXTENSION);
            if is_copy && path.is_file() && fs::remove_file(&path).is_err() {
                eprintln!("sous-titres : copie de la voix restante non effacée");
            }
        }
    }

    /// Efface la copie ; un fichier déjà parti n'est pas une erreur.
    pub fn delete(&self) {
        if let Err(error) = fs::remove_file(&self.path)
            && error.kind() != io::ErrorKind::NotFound
        {
            eprintln!("sous-titres : copie de la voix non effacée");
        }
    }
}

/// Écrit la voix reçue dans le fichier de la copie.
pub struct VoiceCopyWriter {
    file: BufWriter<File>,
    downsampler: VoiceDownsampler,
    converted: Vec<i16>,
}

impl VoiceCopyWriter {
    fn write_voice(&mut self, stereo: &[i16]) -> io::Result<()> {
        self.converted.clear();
        self.downsampler.push(stereo, &mut self.converted);
        for sample in &self.converted {
            self.file.write_all(&sample.to_le_bytes())?;
        }
        Ok(())
    }
}

/// Patron « tee » : la voix part vers l'encodeur (ou le mélange) ET vers la copie. Une copie qui
/// échoue (disque plein) s'arrête seule : elle ne doit jamais abîmer l'enregistrement.
pub struct VoiceCopySink {
    inner: Box<dyn AudioSink>,
    copy: Option<VoiceCopyWriter>,
}

impl VoiceCopySink {
    pub fn new(inner: Box<dyn AudioSink>, copy: VoiceCopyWriter) -> Self {
        Self {
            inner,
            copy: Some(copy),
        }
    }
}

impl AudioSink for VoiceCopySink {
    fn write(&mut self, samples: &[i16]) -> Result<(), MicrophoneError> {
        if let Some(copy) = &mut self.copy
            && copy.write_voice(samples).is_err()
        {
            eprintln!("sous-titres : la copie de la voix s'arrête");
            self.copy = None;
        }
        self.inner.write(samples)
    }
}
