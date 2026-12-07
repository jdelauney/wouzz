// Types de média de la lecture d'une vidéo (voir `video_reader.rs`) : le format demandé pour l'image
// (RGB32) et pour le son (PCM 16 bits stéréo 48 kHz), le type principal d'une piste et la géométrie de
// l'image négociée (taille, octets par ligne, sens des lignes). Appels COM sans état.

use windows::Win32::Media::MediaFoundation::{
    IMFMediaType, IMFSourceReader, MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE,
    MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND,
    MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MFAudioFormat_PCM,
    MFCreateMediaType, MFMediaType_Audio, MFMediaType_Video, MFVideoFormat_RGB32,
};
use windows::core::GUID;

use super::{BYTES_PER_PIXEL, ReadError};
use crate::features::recording::domain::av_clock::{VOICE_CHANNELS, VOICE_SAMPLE_RATE};
use crate::features::recording::domain::video_format::VideoSize;

const AUDIO_BITS: u32 = 16;

/// Le type principal d'une piste (vidéo, audio...), s'il se lit.
pub(super) fn major_type(media_type: &IMFMediaType) -> Option<GUID> {
    // SAFETY : lecture d'un attribut d'un type de média valide.
    unsafe { media_type.GetGUID(&MF_MT_MAJOR_TYPE) }.ok()
}

/// Le format d'image demandé : RGB32 (octets B, G, R, X).
pub(super) fn rgb32_type() -> Result<IMFMediaType, ReadError> {
    // SAFETY : un type neuf, rempli par des attributs simples.
    unsafe {
        let media_type = MFCreateMediaType()?;
        media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        Ok(media_type)
    }
}

/// PCM 16 bits stéréo 48 kHz : le format que l'encodeur reçoit pour la voix (voir `video_encoding.rs`).
pub(super) fn pcm_type() -> Result<IMFMediaType, ReadError> {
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

/// Taille de l'image, octets par ligne, et sens des lignes, d'après le type réellement négocié.
pub(super) fn video_geometry(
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
