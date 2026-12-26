//! Replayable Mock PTY transcripts covering all 4 target instrument families for headless CI.

use crate::parser::{ArgyllEvent, PtyStreamParser};

pub const MOCK_I1DISPLAY_DISPCAL: &str = "\
Opening instrument: X-Rite i1DisplayPro (HID)\n\
Place instrument on test window.\n\
7) Continue on to calibration\n\
Current: Br 118.4 cd/m^2, CCT 6720K, dE 1.42, R +1.4%, G 0.0%, B -2.1%\r\
Current: Br 120.1 cd/m^2, CCT 6510K, dE 0.34, R +0.1%, G 0.0%, B -0.2%\n\
Patch 1 of 96\r\
Patch 48 of 96\r\
Patch 96 of 96\n";

pub const MOCK_I1PRO_CHARTREAD: &str = "\
Opening instrument: X-Rite i1Pro 3\n\
Place instrument on calibration tile and press button.\n\
Ready to read strip A\n\
Strip read succeeded\n\
Ready to read strip B\n\
Strip read failed: scan too fast\n\
Ready to read strip B\n\
Strip read succeeded\n";

pub const MOCK_SPYDER_PERMISSION_ERROR: &str = "\
Opening instrument: Datacolor SpyderX\n\
usb_open_port: failed with EACCES Permission denied on /dev/bus/usb/001/004\n";

pub const MOCK_COLORMUNKI_DIAL_PROMPT: &str = "\
Opening instrument: X-Rite ColorMunki Photo\n\
Set dial to calibrate position and press button.\n\
Place instrument on calibration tile.\n";

pub fn replay_transcript(transcript: &str) -> Vec<ArgyllEvent> {
    let mut parser = PtyStreamParser::default();
    parser.push_chunk(transcript)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{InstrumentFamily, InstrumentPrompt};

    #[test]
    fn replays_all_four_instrument_transcripts() {
        let i1d = replay_transcript(MOCK_I1DISPLAY_DISPCAL);
        assert!(i1d.iter().any(|e| matches!(
            e,
            ArgyllEvent::InstrumentDetected {
                family: InstrumentFamily::I1Display,
                ..
            }
        )));
        assert!(i1d.iter().any(|e| matches!(
            e,
            ArgyllEvent::TuningUpdate(r) if (r.cct_kelvin - 6510.0).abs() < 1.0
        )));
        assert!(i1d.iter().any(|e| matches!(
            e,
            ArgyllEvent::PatchProgress {
                current: 96,
                total: 96
            }
        )));

        let i1p = replay_transcript(MOCK_I1PRO_CHARTREAD);
        assert!(
            i1p.iter()
                .any(|e| matches!(e, ArgyllEvent::Prompt(InstrumentPrompt::CalibrateWhiteTile)))
        );
        assert!(i1p.iter().any(|e| matches!(
            e,
            ArgyllEvent::StripError { row_label, .. } if row_label == "B"
        )));

        let spy = replay_transcript(MOCK_SPYDER_PERMISSION_ERROR);
        assert!(
            spy.iter()
                .any(|e| matches!(e, ArgyllEvent::UsbPermissionDenied { .. }))
        );

        let munki = replay_transcript(MOCK_COLORMUNKI_DIAL_PROMPT);
        assert!(
            munki
                .iter()
                .any(|e| matches!(e, ArgyllEvent::Prompt(InstrumentPrompt::RotateDial { .. })))
        );
    }
}
