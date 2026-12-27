//! Background PTY job runner streaming parsed `ArgyllEvent`s with UTF-8 safe decoding,
//! clean child exit notifications (`JobFinished`), and orphan-preventing `Drop` cleanup.

use crate::mock::replay_transcript;
use crate::parser::{ArgyllEvent, PtyStreamParser};
use crate::pty::{ArgyllPtySession, PtyError};
use std::io::Read;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub struct LiveJobHandle {
    session: Option<ArgyllPtySession>,
    rx: Receiver<ArgyllEvent>,
    finished: bool,
}

impl LiveJobHandle {
    /// Non-blocking drain of all pending parsed events for UI updates.
    pub fn drain_events(&mut self) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            if matches!(ev, ArgyllEvent::JobFinished { .. }) {
                self.finished = true;
            }
            out.push(ev);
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
        if let Some(session) = &mut self.session {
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
        let session = ArgyllPtySession::spawn(program, args, working_dir)?;
        let mut reader = session.take_reader()?;
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let mut parser = PtyStreamParser::default();
            let mut buf = [0_u8; 4096];
            let mut pending: Vec<u8> = Vec::new();
            let mut exit_ok = true;

            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Err(_) => {
                        exit_ok = false;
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
            let _ = tx.send(ArgyllEvent::JobFinished { exit_ok });
        });

        Ok(LiveJobHandle {
            session: Some(session),
            rx,
            finished: false,
        })
    }

    /// Spawns a hardware-free mock session replaying a real instrument transcript.
    pub fn start_mock(transcript: &str) -> LiveJobHandle {
        let (tx, rx) = mpsc::channel();
        for ev in replay_transcript(transcript) {
            let _ = tx.send(ev);
        }
        let _ = tx.send(ArgyllEvent::JobFinished { exit_ok: true });
        LiveJobHandle {
            session: None,
            rx,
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
}
