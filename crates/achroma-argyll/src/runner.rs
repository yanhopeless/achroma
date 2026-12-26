//! Background PTY job runner streaming parsed `ArgyllEvent`s and accepting raw escape-hatch keys.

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
}

impl LiveJobHandle {
    /// Non-blocking drain of all pending parsed events for UI signal updates.
    pub fn drain_events(&self) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }

    /// Raw terminal keystroke pass-through (`Space`, `7`, `r`, `Esc`, etc.).
    pub fn send_raw_keys(&mut self, bytes: &[u8]) -> Result<(), PtyError> {
        if let Some(session) = &mut self.session {
            session.send_raw_keys(bytes)?;
        }
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), PtyError> {
        if let Some(session) = &mut self.session {
            session.kill()?;
        }
        Ok(())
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
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let chunk = String::from_utf8_lossy(&buf[..n]);
                        for ev in parser.push_chunk(&chunk) {
                            if tx.send(ev).is_err() {
                                return;
                            }
                        }
                    }
                }
            }
        });

        Ok(LiveJobHandle {
            session: Some(session),
            rx,
        })
    }

    /// Spawns a hardware-free mock session replaying a real instrument transcript.
    pub fn start_mock(transcript: &str) -> LiveJobHandle {
        let (tx, rx) = mpsc::channel();
        for ev in replay_transcript(transcript) {
            let _ = tx.send(ev);
        }
        LiveJobHandle { session: None, rx }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MOCK_I1DISPLAY_DISPCAL;

    #[test]
    fn mock_job_handle_drains_events() {
        let job = JobRunner::start_mock(MOCK_I1DISPLAY_DISPCAL);
        let events = job.drain_events();
        assert!(events.len() >= 10);
    }
}
