//! End-to-end M0..v0.4 headless benchmark & smoke runner:
//! 16-bit viewport & loupe, CIE/TRC/Strip/Scanner DrawLists, gamut coverage,
//! CCMX 3x3 solver, 4-instrument Mock PTY transcripts, .colproj, and LAN wireless patch server.

use achroma_argyll::mock::{
    MOCK_COLORMUNKI_DIAL_PROMPT, MOCK_I1DISPLAY_DISPCAL, MOCK_I1PRO_CHARTREAD,
    MOCK_SPYDER_PERMISSION_ERROR, replay_transcript,
};
use achroma_charts::{
    CieViewMode, CornerQuad, CropRect, TrcCurves, build_cie_plot, build_scanner_overlay,
    build_strip_workbench_grid, build_trc_plot, render_16bit_viewport_rgba, render_loupe_rgba,
};
use achroma_color::{DISPLAY_P3_PRIMARIES, TargetKind, TargetTemplate, compute_gamut_metrics};
use achroma_net::{PatchPayload, WirelessPatchServer};
use achroma_session::{ColProjBundle, PrinterColorSpace, encode_untagged_16bit_chart_tiff};
use std::time::Instant;

fn main() {
    // 1. 16-bit 4800x3200 (~92 MB RGB16) viewport & 2.5x touch loupe throughput
    let src_w = 4800_u32;
    let src_h = 3200_u32;
    let buf = vec![32768_u16; (src_w as usize) * (src_h as usize) * 3];
    let t0 = Instant::now();
    let tile = render_16bit_viewport_rgba(
        &buf,
        (src_w, src_h),
        CropRect {
            x: 400,
            y: 300,
            width: 2400,
            height: 1600,
        },
        (1280, 800),
    );
    let vp_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let loupe = render_loupe_rgba(&buf, src_w, src_h, 1200, 900, 128);
    assert_eq!((tile.width, tile.height), (1280, 800));
    assert_eq!(tile.rgba8.len(), 1280 * 800 * 4);
    assert_eq!((loupe.width, loupe.height), (128, 128));
    println!(
        "[M0 Viewport] 4800x3200 RGB16 -> {}x{} RGBA8 in {:.2} ms | loupe {}x{}",
        tile.width, tile.height, vp_ms, loupe.width, loupe.height
    );

    // 2. Gamut coverage & scientific charts
    let gm = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);
    assert!(gm.p3_coverage_pct > 99.0);
    assert!(gm.srgb_coverage_pct > 99.0);
    let cie = build_cie_plot(
        640.0,
        480.0,
        CieViewMode::Cie1931Xy,
        Some(DISPLAY_P3_PRIMARIES),
        None,
    );
    let trc = build_trc_plot(640.0, 480.0, &TrcCurves::identity(256));
    let strips = build_strip_workbench_grid(420.0, 220.0, 12, 18, 4, 4, None);
    let tmpl = TargetTemplate::build(TargetKind::It872Reflective, 0.8);
    let scanner = build_scanner_overlay(
        420.0,
        240.0,
        CornerQuad {
            top_left: (20.0, 20.0),
            top_right: (400.0, 20.0),
            bottom_right: (400.0, 220.0),
            bottom_left: (20.0, 220.0),
        },
        &tmpl,
        &["B04".into()],
        Some(0),
    );
    assert!(!cie.ops.is_empty());
    assert!(!trc.ops.is_empty());
    assert!(!strips.ops.is_empty());
    assert!(!scanner.ops.is_empty());
    println!(
        "[v0.1-v0.3 Charts] P3={:.1}% sRGB={:.1}% | CIE={} TRC={} Strips={} Scanner={}",
        gm.p3_coverage_pct,
        gm.srgb_coverage_pct,
        cie.ops.len(),
        trc.ops.len(),
        strips.ops.len(),
        scanner.ops.len()
    );

    // 3. Printer .colproj + untagged 16-bit chart TIFF
    let mut bundle = ColProjBundle::new_printer_job(
        "Epson_P900_Baryta",
        PrinterColorSpace::Rgb,
        "A4",
        22,
        24,
        1,
    );
    bundle.record_strip_accepted("A");
    let tiff = encode_untagged_16bit_chart_tiff(12, 8, 8).unwrap();
    assert_eq!(&tiff[0..2], b"II");
    assert_eq!(
        bundle
            .manifest
            .strip_progress
            .as_ref()
            .unwrap()
            .completed_rows
            .len(),
        1
    );
    println!(
        "[v0.2 Session] .colproj {} ({} completed) | untagged 16-bit TIFF={} bytes",
        bundle.manifest.name,
        bundle.manifest.strip_progress.unwrap().completed_rows.len(),
        tiff.len()
    );

    // 4. 4-instrument Mock PTY replay
    for (name, sample) in [
        ("i1Display", MOCK_I1DISPLAY_DISPCAL),
        ("i1Pro", MOCK_I1PRO_CHARTREAD),
        ("Spyder", MOCK_SPYDER_PERMISSION_ERROR),
        ("ColorMunki", MOCK_COLORMUNKI_DIAL_PROMPT),
    ] {
        let events = replay_transcript(sample);
        assert!(
            !events.is_empty(),
            "mock transcript {name} produced zero events"
        );
        println!("[v0.1 PTY:{name}] parsed {} events", events.len());
    }

    // 5. v0.4 Wireless LAN Patch Server check
    let server = WirelessPatchServer::start("127.0.0.1:0").unwrap();
    server.set_patch(PatchPayload {
        r: 0.85,
        g: 0.85,
        b: 0.85,
        window_scale: 0.10,
        bg_gray: 0.0,
        sequence: 0,
    });
    assert!(server.current_patch().sequence >= 1);
    assert!(server.lan_url().contains("?token="));
    println!(
        "[v0.4 NetPatch] listening on http://{} (seq={})",
        server.local_addr(),
        server.current_patch().sequence
    );
}
