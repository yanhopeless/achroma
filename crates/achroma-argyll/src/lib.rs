//! ArgyllCMS 3.0+ external binary discovery, command building, PTY state machine,
//! and replayable mock instrument fixtures.

pub mod command;
pub mod mock;
pub mod parser;
pub mod pty;
pub mod version;

pub use command::{DisplayCalArgs, SpotReadArgs, TargetGenArgs};
pub use parser::{ArgyllEvent, InstrumentFamily, InstrumentPrompt, PtyStreamParser, TuningReading};
pub use version::{
    ArgyllVersion, BinaryAvailability, OFFICIAL_3_5_0_MANIFEST, check_version_floor,
};
