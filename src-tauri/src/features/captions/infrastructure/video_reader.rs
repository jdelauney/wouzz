// Lecture d'une vidéo par Media Foundation (Source Reader) : les images en BGRA, rangées comme
// l'encodeur de `windows-capture` les attend (ligne du bas d'abord, sans marge de fin de ligne), et le
// son en PCM 16 bits stéréo 48 kHz, comme l'enregistrement l'écrit. La vidéo est ouverte en lecture
// seule : Media Foundation n'écrit jamais dans le fichier lu.
//
// Format de sortie : `MFVideoFormat_RGB32` (octets B, G, R, X) avec le traitement vidéo du lecteur
// (conversion NV12 vers RGB). Le sens des lignes se lit dans `MF_MT_DEFAULT_STRIDE` (négatif : la
// ligne du bas est la première en mémoire) ; l'image est remise dans le sens de l'encodeur ici.

use std::path::Path;

use windows::Win32::Media::MediaFoundation::{
    IMFAttributes, IMFMediaType, IMFSample, IMFSourceReader, MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
    MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS,
    MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE,
    MF_MT_SUBTYPE, MF_PD_DURATION, MF_SOURCE_READER_ANY_STREAM,
    MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, MF_SOURCE_READER_MEDIASOURCE,
    MF_SOURCE_READERF_ENDOFSTREAM, MFAudioFormat_PCM, MFCreateAttributes, MFCreateMediaType,
    MFCreateSourceReaderFromURL, MFMediaType_Audio, MFMediaType_Video, MFVideoFormat_RGB32,
};
use windows::core::{GUID, HSTRING};

use super::media_session::MediaSession;
use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::domain::video_format::VideoSize;

const BYTES_PER_PIXEL: usize = 4;
const AUDIO_BITS: u32 = 16;
const OPAQUE: u8 = 255;

/// Ce que la lecture ne peut pas faire. Le détail va au journal, jamais au créateur.
#[derive(Debug)]
pub struct ReadError(pub String);

impl From<windows::core::Error> for ReadError {
    fn from(error: windows::core::Error) -> Self {
        Self(error.to_string())
    }
}

/// Un élément lu dans la vidéo, dans l'ordre du fichier.
pub enum Decoded {
    /// Une image : `pixels` en BGRA, ligne du bas d'abord ; `timestamp` en centaines de nanosecondes.
    Image { timestamp: i64, pixels: Vec<u8> },
    /// Du son PCM 16 bits stéréo 48 kHz entrelacé.
    Sound(Vec<u8>),
}

/// Où sont l'image et le son dans la vidéo.
struct Streams {
    video: u32,
    audio: Option<u32>,
}

pub struct VideoReader {
    reader: IMFSourceReader,
    streams: Streams,
    pub size: VideoSize,
    /// Durée de la vidéo en centaines de nanosecondes ; 0 si le fichier ne l'annonce pas.
    pub duration: i64,
    /// Octets d'une ligne d'image dans la mémoire de Media Foundation (valeur absolue du pas).
    pitch: usize,
    is_bottom_up: bool,
    /// Les images sont lues (sinon seul le son l'est, sans décoder l'image).
    with_images: bool,
    ended_streams: usize,
    // Dernier champ : Media Foundation s'arrête après la fermeture du lecteur.
    _session: MediaSession,
}

impl VideoReader {
    pub fn open(path: &Path) -> Result<Self, ReadError> {
        Self::open_streams(path, true)
    }

    /// Ouvre la vidéo pour son son seul : aucune image n'est décodée (`size` reste nulle).
    pub fn open_sound_only(path: &Path) -> Result<Self, ReadError> {
        Self::open_streams(path, false)
    }

    fn open_streams(path: &Path, with_images: bool) -> Result<Self, ReadError> {
        let session = MediaSession::start()?;
        let reader = create_reader(path)?;
        let streams = find_streams(&reader)?;
        // SAFETY : appels COM sur un lecteur valide ; les indices viennent de `find_streams`.
        unsafe {
            reader.SetStreamSelection(MF_SOURCE_READER_ANY_STREAM.0 as u32, false)?;
            if with_images {
                reader.SetStreamSelection(streams.video, true)?;
                reader.SetCurrentMediaType(streams.video, None, &rgb32_type()?)?;
            }
            if let Some(audio) = streams.audio {
                reader.SetStreamSelection(audio, true)?;
                reader.SetCurrentMediaType(audio, None, &pcm_type()?)?;
            }
        }
        let (size, pitch, is_bottom_up) = if with_images {
            video_geometry(&reader, streams.video)?
        } else {
            (
                VideoSize {
                    width: 0,
                    height: 0,
                },
                0,
                false,
            )
        };
        let duration = duration_of(&reader);
        Ok(Self {
            reader,
            streams,
            size,
            duration,
            pitch,
            is_bottom_up,
            with_images,
            ended_streams: 0,
            _session: session,
        })
    }

    pub fn has_sound(&self) -> bool {
        self.streams.audio.is_some()
    }

    /// Le prochain élément, ou `None` quand toutes les pistes sont finies.
    pub fn read_next(&mut self) -> Result<Option<Decoded>, ReadError> {
        let wanted = usize::from(self.with_images) + usize::from(self.has_sound());
        while self.ended_streams < wanted {
            let (index, flags, timestamp, sample) = self.read_sample()?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                self.ended_streams += 1;
            }
            let Some(sample) = sample else { continue };
            return Ok(Some(if index == self.streams.video {
                Decoded::Image {
                    timestamp,
                    pixels: self.image_of(&sample)?,
                }
            } else {
                Decoded::Sound(bytes_of(&sample)?)
            }));
        }
        Ok(None)
    }

    fn read_sample(&self) -> Result<(u32, u32, i64, Option<IMFSample>), ReadError> {
        let (mut index, mut flags, mut timestamp) = (0u32, 0u32, 0i64);
        let mut sample: Option<IMFSample> = None;
        // SAFETY : les pointeurs désignent des variables locales vivantes pendant l'appel.
        unsafe {
            self.reader.ReadSample(
                MF_SOURCE_READER_ANY_STREAM.0 as u32,
                0,
                Some(&mut index),
                Some(&mut flags),
                Some(&mut timestamp),
                Some(&mut sample),
            )?;
        }
        Ok((index, flags, timestamp, sample))
    }

    /// L'image remise dans le sens de l'encodeur, sans marge de fin de ligne, opaque.
    fn image_of(&self, sample: &IMFSample) -> Result<Vec<u8>, ReadError> {
        let source = bytes_of(sample)?;
        let row = self.size.width as usize * BYTES_PER_PIXEL;
        let rows = self.size.height as usize;
        if self.pitch < row || source.len() < self.pitch * (rows - 1) + row {
            return Err(ReadError("image plus courte que prévu".into()));
        }
        let mut pixels = Vec::with_capacity(row * rows);
        for out_row in 0..rows {
            // Le plus bas d'abord : en mémoire déjà (pas négatif), ou en lisant de bas en haut.
            let source_row = if self.is_bottom_up {
                out_row
            } else {
                rows - 1 - out_row
            };
            pixels.extend_from_slice(&source[source_row * self.pitch..][..row]);
        }
        for pixel in pixels.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
            pixel[3] = OPAQUE;
        }
        Ok(pixels)
    }
}

fn create_reader(path: &Path) -> Result<IMFSourceReader, ReadError> {
    let mut attributes: Option<IMFAttributes> = None;
    // SAFETY : `attributes` reçoit un objet COM créé par Media Foundation.
    unsafe {
        MFCreateAttributes(&mut attributes, 1)?;
        let attributes = attributes.ok_or_else(|| ReadError("attributs absents".into()))?;
        attributes.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
        Ok(MFCreateSourceReaderFromURL(
            &HSTRING::from(path.as_os_str()),
            &attributes,
        )?)
    }
}

/// Cherche l'image et le son parmi les pistes natives du fichier.
fn find_streams(reader: &IMFSourceReader) -> Result<Streams, ReadError> {
    let (mut video, mut audio) = (None, None);
    for index in 0.. {
        // SAFETY : appel COM ; une piste inexistante renvoie une erreur, qui termine la boucle.
        let Ok(native) = (unsafe { reader.GetNativeMediaType(index, 0) }) else {
            break;
        };
        match major_type(&native) {
            Some(kind) if kind == MFMediaType_Video && video.is_none() => video = Some(index),
            Some(kind) if kind == MFMediaType_Audio && audio.is_none() => audio = Some(index),
            _ => {}
        }
    }
    let video = video.ok_or_else(|| ReadError("aucune image dans la vidéo".into()))?;
    Ok(Streams { video, audio })
}

fn major_type(media_type: &IMFMediaType) -> Option<GUID> {
    // SAFETY : lecture d'un attribut d'un type de média valide.
    unsafe { media_type.GetGUID(&MF_MT_MAJOR_TYPE) }.ok()
}

fn rgb32_type() -> Result<IMFMediaType, ReadError> {
    // SAFETY : un type neuf, rempli par des attributs simples.
    unsafe {
        let media_type = MFCreateMediaType()?;
        media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        Ok(media_type)
    }
}

/// PCM 16 bits stéréo 48 kHz : le format que l'encodeur reçoit pour la voix (voir `video_encoding.rs`).
fn pcm_type() -> Result<IMFMediaType, ReadError> {
    let channels = VOICE_CHANNELS as u32;
    let block_align = channels * AUDIO_BITS / 8;
    // SAFETY : un type neuf, rempli par des attributs simples.
    unsafe {
        let media_type = MFCreateMediaType()?;
        media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        media_type.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        media_type.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
        media_type.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, VOICE_SAMPLE_RATE)?;
        media_type.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, AUDIO_BITS)?;
        media_type.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, block_align)?;
        media_type.SetUINT32(
            &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
            block_align * VOICE_SAMPLE_RATE,
        )?;
        Ok(media_type)
    }
}

/// La durée annoncée par le fichier ; 0 si elle manque (l'avancement reste alors à 0 %).
fn duration_of(reader: &IMFSourceReader) -> i64 {
    // SAFETY : appel COM sur un lecteur valide ; la valeur rendue est possédée par ce code.
    let value = unsafe {
        reader.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
    };
    value
        .ok()
        .and_then(|duration| u64::try_from(&duration).ok())
        .map_or(0, |ticks| i64::try_from(ticks).unwrap_or(0))
}

/// Taille de l'image, octets par ligne, et sens des lignes, d'après le type réellement négocié.
fn video_geometry(
    reader: &IMFSourceReader,
    stream: u32,
) -> Result<(VideoSize, usize, bool), ReadError> {
    // SAFETY : lecture d'attributs du type courant d'une piste valide.
    let (packed, stride) = unsafe {
        let current = reader.GetCurrentMediaType(stream)?;
        (
            current.GetUINT64(&MF_MT_FRAME_SIZE)?,
            current.GetUINT32(&MF_MT_DEFAULT_STRIDE).ok(),
        )
    };
    let size = VideoSize {
        width: (packed >> 32) as u32,
        height: packed as u32,
    };
    let default_pitch = size.width as usize * BYTES_PER_PIXEL;
    // Un pas négatif : la ligne du bas est la première en mémoire. Sans pas annoncé, des lignes jointives.
    let stride = stride.map_or(default_pitch as i32, |raw| raw as i32);
    Ok((size, stride.unsigned_abs() as usize, stride < 0))
}

/// Les octets d'un échantillon, copiés (la mémoire de Media Foundation est rendue aussitôt).
fn bytes_of(sample: &IMFSample) -> Result<Vec<u8>, ReadError> {
    // SAFETY : la mémoire verrouillée n'est lue que pendant le verrou, sur `length` octets.
    unsafe {
        let buffer = sample.ConvertToContiguousBuffer()?;
        let (mut data, mut length) = (std::ptr::null_mut::<u8>(), 0u32);
        buffer.Lock(&mut data, None, Some(&mut length))?;
        let bytes = std::slice::from_raw_parts(data, length as usize).to_vec();
        buffer.Unlock()?;
        Ok(bytes)
    }
}
