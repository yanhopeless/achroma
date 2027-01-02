//! Background PTY job runner streaming parsed `ArgyllEvent`s with UTF-8 safe decoding,
//! clean child exit notifications (`JobFinished`), and orphan-preventing `Drop` cleanup.

use crate::mock::replay_transcript;
use crate::parser::{ArgyllEvent, PtyStreamParser};
use crate::pty::{ArgyllPtySession, PtyError};
use std::io::Read;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

pub struct LiveJobHandle {
    session: Option<ArgyllPtySession>,
    rx: Receiver<ArgyllEvent>,
    exit_ok: Option<bool>,
    finished: bool,
}

impl LiveJobHandle {
    /// Non-blocking drain of all pending parsed events for UI updates.
    pub fn drain_events(&mut self) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        if self.finished {
            return out;
        }
        // EOF can precede process exit, and ConPTY may not close the reader
        // until we release the master. Wait for both before reporting success.
        if let Some(session) = self.session.as_mut() {
            match session.try_wait() {
                Ok(None) => {}
                Ok(Some(ok)) => {
                    self.exit_ok = Some(ok);
                    self.session = None;
                }
                Err(err) => {
                    out.push(ArgyllEvent::RawLine(format!("PTY wait failed: {err}")));
                    let _ = session.kill();
                    self.exit_ok = Some(false);
                    self.session = None;
                }
            }
        }
        loop {
            match self.rx.try_recv() {
                Ok(ev) => out.push(ev),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    if let Some(exit_ok) = self.exit_ok {
                        out.push(ArgyllEvent::JobFinished { exit_ok });
                        self.finished = true;
                    }
                    break;
                }
            }
        }
        out
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Raw terminal keystroke pass-through (`Space`, `7`, `r`, `Esc`, etc.).
    pub fn send_raw_keys(&mut self, bytes: &[u8]) -> Result<(), PtyError> {
        if let Some(session) = &mut self.session {
            session.send_raw_keys(bytes)?;
        }
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), PtyError> {
        self.finished = true;
        if let Some(mut session) = self.session.take() {
            session.kill()?;
        }
        Ok(())
    }
}

impl Drop for LiveJobHandle {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

pub struct JobRunner;

impl JobRunner {
    pub fn start_pty(
        program: &Path,
        args: &[String],
        working_dir: Option<&Path>,
    ) -> Result<LiveJobHandle, PtyError> {
        Self::start_pty_with_env(program, args, working_dir, &[])
    }

    pub fn start_pty_with_env(
        program: &Path,
        args: &[String],
        working_dir: Option<&Path>,
        env_vars: &[(&str, &str)],
    ) -> Result<LiveJobHandle, PtyError> {
        let mut session = ArgyllPtySession::spawn_with_env(program, args, working_dir, env_vars)?;
        let mut reader = session.take_reader().inspect_err(|_| {
            let _ = session.kill();
        })?;
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let mut parser = PtyStreamParser::default();
            let mut buf = [0_u8; 4096];
            let mut pending: Vec<u8> = Vec::new();

            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    // On Linux, closing the PTY slave naturally raises EIO (errno 5) on master read.
                    #[cfg(target_os = "linux")]
                    Err(e) if e.raw_os_error() == Some(5) => break,
                    Err(e) => {
                        let _ = tx.send(ArgyllEvent::RawLine(format!("PTY read failed: {e}")));
                        break;
                    }
                    Ok(n) => {
                        pending.extend_from_slice(&buf[..n]);
                        let valid_prefix = valid_utf8_prefix_len(&pending);
                        if valid_prefix > 0 {
                            let text =
                                String::from_utf8_lossy(&pending[..valid_prefix]).into_owned();
                            pending.drain(..valid_prefix);
                            for ev in parser.push_chunk(&text) {
                                if tx.send(ev).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                }
            }
            if !pending.is_empty() {
                let tail = String::from_utf8_lossy(&pending).into_owned();
                for ev in parser.push_chunk(&tail) {
                    let _ = tx.send(ev);
                }
            }
            for ev in parser.push_chunk("\n") {
                let _ = tx.send(ev);
            }
            for ev in parser.finish() {
                let _ = tx.send(ev);
            }
        });

        Ok(LiveJobHandle {
            session: Some(session),
            rx,
            exit_ok: None,
            finished: false,
        })
    }

    /// Spawns a hardware-free mock session replaying a real instrument transcript.
    pub fn start_mock(transcript: &str) -> LiveJobHandle {
        let (tx, rx) = mpsc::channel();
        for ev in replay_transcript(transcript) {
            let _ = tx.send(ev);
        }
        LiveJobHandle {
            session: None,
            rx,
            exit_ok: Some(true),
            finished: false,
        }
    }
}

fn valid_utf8_prefix_len(bytes: &[u8]) -> usize {
    match std::str::from_utf8(bytes) {
        Ok(_) => bytes.len(),
        Err(err) => {
            if err.error_len().is_none() {
                // Incomplete trailing multi-byte sequence — wait for next chunk.
                err.valid_up_to()
            } else {
                // Truly invalid byte sequence — decode lossily up to end.
                bytes.len()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MOCK_I1DISPLAY_DISPCAL;

    #[test]
    fn mock_job_handle_drains_events_and_finishes() {
        let mut job = JobRunner::start_mock(MOCK_I1DISPLAY_DISPCAL);
        let events = job.drain_events();
        assert!(events.len() >= 10);
        assert!(job.is_finished());
    }

    #[cfg(all(unix, not(target_os = "ios")))]
    #[test]
    fn pty_reports_child_status_after_the_last_line() {
        use std::time::{Duration, Instant};
        for code in [0, 19] {
            let mut job = JobRunner::start_pty(
                Path::new("/bin/sh"),
                &[
                    "-c".into(),
                    format!("printf 'Patch 1 of 2\\nlast line'; exit {code}"),
                ],
                None,
            )
            .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut events = Vec::new();
            while !job.is_finished() {
                assert!(Instant::now() < deadline, "PTY did not finish");
                events.extend(job.drain_events());
                thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(
                events.pop(),
                Some(ArgyllEvent::JobFinished { exit_ok: code == 0 })
            );
            assert_eq!(events.pop(), Some(ArgyllEvent::RawLine("last line".into())));
            assert!(events.contains(&ArgyllEvent::PatchProgress {
                current: 1,
                total: 2
            }));
            assert!(job.drain_events().is_empty());
        }
    }
}
