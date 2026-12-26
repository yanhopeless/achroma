//! M0 headless stress probe: validates 16-bit scanner viewport crop/scale throughput,
//! CIE/TRC DrawList generation, and all 4 instrument Mock PTY transcripts.

use achroma_argyll::mock::{
    MOCK_COLORMUNKI_DIAL_PROMPT, MOCK_I1DISPLAY_DISPCAL, MOCK_I1PRO_CHARTREAD,
    MOCK_SPYDER_PERMISSION_ERROR, replay_transcript,
};
use achroma_charts::cie_plot::DISPLAY_P3_PRIMARIES;
use achroma_charts::{
    CieViewMode, TrcCurves, build_cie_plot, build_trc_plot, render_16bit_viewport_rgba,
};
use achroma_session::{ProjectKind, ProjectManifest};
use std::time::Instant;

fn main() {
    let manifest = ProjectManifest {
        schema_version: 1,
        name: "M0_Preview".to_owned(),
        kind: ProjectKind::Display,
        instrument_model: Some("i1Display Pro".to_owned()),
        notes: String::new(),
        strip_progress: None,
    };
    println!(
        "[M0 Session] manifest ready: {} ({:?})",
        manifest.name, manifest.kind
    );
    // 1. 16-bit 4800x3200 (~92 MB RGB16) viewport downsample benchmark
    let src_w = 4800_u32;
    let src_h = 3200_u32;
    let buf = vec![32768_u16; (src_w as usize) * (src_h as usize) * 3];
    let t0 = Instant::now();
    let tile = render_16bit_viewport_rgba(&buf, src_w, src_h, 400, 300, 2400, 1600, 1280, 800);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "[M0 Viewport] 4800x3200 RGB16 -> {}x{} RGBA8 ({} bytes) in {:.2} ms",
        tile.width,
        tile.height,
        tile.rgba8.len(),
        elapsed_ms
    );

    // 2. CIE + TRC DrawList check
    let cie = build_cie_plot(
        640.0,
        480.0,
        CieViewMode::Cie1931Xy,
        Some(DISPLAY_P3_PRIMARIES),
        None,
    );
    let trc = build_trc_plot(640.0, 480.0, &TrcCurves::identity(256));
    println!(
        "[M0 Charts] CIE ops={}, TRC ops={}",
        cie.ops.len(),
        trc.ops.len()
    );

    // 3. 4-instrument Mock PTY transcript check
    for (name, sample) in [
        ("i1Display", MOCK_I1DISPLAY_DISPCAL),
        ("i1Pro", MOCK_I1PRO_CHARTREAD),
        ("Spyder", MOCK_SPYDER_PERMISSION_ERROR),
        ("ColorMunki", MOCK_COLORMUNKI_DIAL_PROMPT),
    ] {
        let events = replay_transcript(sample);
        println!("[M0 PTY:{name}] parsed {} events", events.len());
    }
}
