//! ArgyllCMS 3.0+ discovery, full command builders, streaming PTY state machine,
//! background live job runner, and replayable 4-instrument mock fixtures.

pub mod command;
pub mod discovery;
pub mod dweb_bridge;
pub mod installer;
pub mod mock;
pub mod parser;
pub mod pty;
pub mod runner;
pub mod version;

pub use command::{
    CalQuality, CcxxMakeArgs, ChartReadArgs, ColLinkArgs, ColProfAlgorithm, ColProfArgs,
    DispReadArgs, DispWinArgs, DisplayCalArgs, OemInstArgs, PrintTargArgs, ProfCheckArgs,
    ScanInArgs, SpotReadArgs, TargetGenArgs, ToneCurveTarget, sanitize_argyll_stem,
    sanitize_flag_token,
};
pub use discovery::{
    bundled_sidecar_dirs, default_managed_argyll_dir, discover_argyll, resolve_ref_file,
    resolve_tool_path,
};
pub use dweb_bridge::{DwebPatchBridge, parse_dweb_rgb};
pub use installer::{
    InstallError, InstallReport, download_and_install_official_argyll, install_argyll_archive,
};
pub use parser::{
    ArgyllEvent, InstrumentFamily, InstrumentPrompt, PtyStreamParser, SpotReading, TuningReading,
};
pub use runner::{JobRunner, LiveJobHandle};
pub use version::{
    ARGYLL_3_5_0_SRC_URL, ArgyllVersion, BinaryAvailability, OFFICIAL_3_5_0_MANIFEST,
    OfficialArchiveEntry, check_version_floor, manifest_for_current_target, sha256_hex,
    verify_sha256_hex,
};
