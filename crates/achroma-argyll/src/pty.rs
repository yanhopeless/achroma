//! Cross-platform PTY session driver (Unix PTY / Windows ConPTY) with raw keystroke escape hatch,
//! plus a clean sandbox stub for iOS (`target_os = "ios"`).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PtyError {
    #[error("failed to allocate PTY: {0}")]
    Open(String),
    #[error("failed to spawn Argyll process: {0}")]
    Spawn(String),
    #[error("PTY I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(not(target_os = "ios"))]
mod native {
    use super::PtyError;
    use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
    use std::io::{Read, Write};
    use std::path::Path;

    pub struct ArgyllPtySession {
        master: Box<dyn MasterPty + Send>,
        writer: Box<dyn Write + Send>,
        child: Box<dyn portable_pty::Child + Send + Sync>,
    }

    impl ArgyllPtySession {
        pub fn spawn(
            program: &Path,
            args: &[String],
            working_dir: Option<&Path>,
        ) -> Result<Self, PtyError> {
            Self::spawn_with_env(program, args, working_dir, &[])
        }

        pub fn spawn_with_env(
            program: &Path,
            args: &[String],
            working_dir: Option<&Path>,
            env_vars: &[(&str, &str)],
        ) -> Result<Self, PtyError> {
            let pty_system = native_pty_system();
            let pair = pty_system
                .openpty(PtySize {
                    rows: 32,
                    cols: 120,
                    pixel_width: 0,
                    pixel_height: 0,
                })
                .map_err(|e| PtyError::Open(e.to_string()))?;

            let mut cmd = CommandBuilder::new(program);
            for arg in args {
                cmd.arg(arg);
            }
            for &(k, v) in env_vars {
                cmd.env(k, v);
            }
            if let Some(dir) = working_dir {
                cmd.cwd(dir);
            }

            let writer = pair
                .master
                .take_writer()
                .map_err(|e| PtyError::Open(e.to_string()))?;
            let child = pair
                .slave
                .spawn_command(cmd)
                .map_err(|e| PtyError::Spawn(e.to_string()))?;
            drop(pair.slave);

            Ok(Self {
                master: pair.master,
                writer,
                child,
            })
        }

        pub fn take_reader(&self) -> Result<Box<dyn Read + Send>, PtyError> {
            self.master
                .try_clone_reader()
                .map_err(|e| PtyError::Open(e.to_string()))
        }

        /// Sends raw keystrokes (e.g. `b" "`, `b"7"`, `b"\x1b"`) directly into Argyll's PTY.
        pub fn send_raw_keys(&mut self, bytes: &[u8]) -> Result<(), PtyError> {
            self.writer.write_all(bytes)?;
            self.writer.flush()?;
            Ok(())
        }

        pub fn try_wait(&mut self) -> Result<Option<bool>, PtyError> {
            Ok(self.child.try_wait()?.map(|status| status.success()))
        }

        pub fn kill(&mut self) -> Result<(), PtyError> {
            if self.child.try_wait()?.is_none() {
                let _ = self.child.kill();
                // Bounded non-hanging reap so UI threads never deadlock on stuck grandchildren
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(400);
                while std::time::Instant::now() < deadline {
                    if self.child.try_wait()?.is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
            }
            Ok(())
        }
    }
}

#[cfg(target_os = "ios")]
mod native {
    use super::PtyError;
    use std::io::Read;
    use std::path::Path;

    pub struct ArgyllPtySession;

    impl ArgyllPtySession {
        pub fn spawn(
            program: &Path,
            args: &[String],
            working_dir: Option<&Path>,
        ) -> Result<Self, PtyError> {
            Self::spawn_with_env(program, args, working_dir, &[])
        }

        pub fn spawn_with_env(
            _program: &Path,
            _args: &[String],
            _working_dir: Option<&Path>,
            _env_vars: &[(&str, &str)],
        ) -> Result<Self, PtyError> {
            Err(PtyError::Spawn(
                "Local ArgyllCMS PTY subprocesses are unavailable in the iOS sandbox; use Wireless Patch Receiver or a desktop companion."
                    .into(),
            ))
        }

        pub fn take_reader(&self) -> Result<Box<dyn Read + Send>, PtyError> {
            Err(PtyError::Open("PTY unavailable on iOS".into()))
        }

        pub fn send_raw_keys(&mut self, _bytes: &[u8]) -> Result<(), PtyError> {
            Ok(())
        }

        pub fn try_wait(&mut self) -> Result<Option<bool>, PtyError> {
            Ok(Some(false))
        }

        pub fn kill(&mut self) -> Result<(), PtyError> {
            Ok(())
        }
    }
}

pub use native::ArgyllPtySession;
