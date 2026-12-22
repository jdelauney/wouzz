// Enveloppe du programme `ffmpeg` : lancé sans fenêtre de console, en priorité basse, dans un « Job
// Object » de Windows. Le `ffmpeg` de certains installeurs (Scoop) est un relais qui lance le vrai
// programme : fermer le Job Object arrête les deux, et Windows le ferme aussi si Wouzz quitte.
//
// Les deux sorties doivent être vidées en continu (`drain_lines`), sinon `ffmpeg` se bloque.

use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdout, Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
use windows::core::PCWSTR;

pub struct FfmpegProcess {
    child: Child,
    job: OwnedHandle,
}

impl FfmpegProcess {
    /// Lance `program` (chemin absolu) avec ces arguments, passés un à un.
    pub fn spawn(program: &Path, arguments: &[OsString]) -> io::Result<Self> {
        Self::spawn_in(program, arguments, None)
    }

    /// De même, en travaillant dans `folder`.
    pub fn spawn_in(
        program: &Path,
        arguments: &[OsString],
        folder: Option<&Path>,
    ) -> io::Result<Self> {
        let job = kill_on_close_job()?;
        let mut command = Command::new(program);
        if let Some(folder) = folder {
            command.current_dir(folder);
        }
        let mut child = command
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0)
            .spawn()?;
        // Juste après le lancement : le relais n'a pas encore eu le temps de lancer le vrai programme.
        // SAFETY : les deux poignées sont ouvertes et appartiennent à `job` et `child`.
        let assigned = unsafe {
            AssignProcessToJobObject(HANDLE(job.as_raw_handle()), HANDLE(child.as_raw_handle()))
        };
        if let Err(error) = assigned {
            // Sans Job Object, rien ne garantit l'arrêt : mieux vaut ne pas exporter.
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other(error));
        }
        Ok(Self { child, job })
    }

    pub fn take_output(&mut self) -> (Option<ChildStdout>, Option<ChildStderr>) {
        (self.child.stdout.take(), self.child.stderr.take())
    }

    /// Le code de sortie, ou `None` tant que le programme tourne.
    pub fn try_finished(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    /// Demande à `ffmpeg` de s'arrêter proprement : la touche `q`, sur son entrée.
    pub fn request_quit(&mut self) {
        if let Some(input) = self.child.stdin.as_mut() {
            // Un échec veut dire qu'il est déjà en train de finir.
            let _ = input.write_all(b"q").and_then(|()| input.flush());
        }
    }

    /// Arrête tout, sans attendre : le relais et le programme qu'il a lancé.
    pub fn kill(&mut self) {
        // SAFETY : poignée du Job Object, ouverte tant que `self` vit.
        if unsafe { TerminateJobObject(HANDLE(self.job.as_raw_handle()), 1) }.is_err() {
            let _ = self.child.kill();
        }
    }
}

impl Drop for FfmpegProcess {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            self.kill();
            let _ = self.child.wait();
        }
    }
}

/// Temps entre deux regards sur un programme qu'on attend.
const WAIT_TICK: Duration = Duration::from_millis(20);

/// Lance `program` pour le lire : chaque ligne de sa sortie va à `on_line`. Attend sa fin tant que
/// `keeps_waiting` le dit. `None` : pas lancé, ou abandonné (la fermeture du Job Object l'arrête).
pub(super) fn run_reading(
    program: &Path,
    arguments: &[OsString],
    on_line: impl FnMut(&str) + Send + 'static,
    mut keeps_waiting: impl FnMut() -> bool,
) -> Option<ExitStatus> {
    let mut process = FfmpegProcess::spawn(program, arguments).ok()?;
    let (output, errors) = process.take_output();
    let readers = [drain_lines(output, on_line), drain_lines(errors, |_| {})];
    let status = loop {
        match process.try_finished() {
            Ok(None) if keeps_waiting() => thread::sleep(WAIT_TICK),
            status => break status.ok().flatten(),
        }
    };
    // Avant d'attendre les lecteurs : plus aucun programme ne doit tenir les sorties.
    drop(process);
    for reader in readers {
        let _ = reader.join();
    }
    status
}

/// Un Job Object dont la fermeture arrête tous les programmes qu'il contient.
fn kill_on_close_job() -> io::Result<OwnedHandle> {
    // SAFETY : sans attributs ni nom ; la poignée rendue nous appartient.
    let handle = unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(io::Error::other)?;
    // SAFETY : poignée valide que personne d'autre ne ferme : `OwnedHandle` la fermera une fois.
    let job = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY : la structure et sa taille correspondent à la classe demandée, lues pendant l'appel.
    unsafe {
        SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    }
    .map_err(io::Error::other)?;
    Ok(job)
}

/// Lit une sortie ligne par ligne, sur un fil à part, jusqu'à sa fermeture. Un octet hors UTF-8 (nom de
/// fichier, métadonnée) n'arrête pas la lecture.
pub fn drain_lines(
    output: Option<impl Read + Send + 'static>,
    mut on_line: impl FnMut(&str) + Send + 'static,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let Some(output) = output else {
            return;
        };
        let mut reader = BufReader::new(output);
        let mut bytes = Vec::new();
        while reader
            .read_until(b'\n', &mut bytes)
            .is_ok_and(|read| read > 0)
        {
            on_line(String::from_utf8_lossy(&bytes).trim_end());
            bytes.clear();
        }
    })
}
