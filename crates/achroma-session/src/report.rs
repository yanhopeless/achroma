//! Self-contained single-file HTML verification report generator (zero external assets,
//! `@media print` paper-friendly stylesheet, inline SVG CIE 1931 spectral locus + sRGB/P3/Rec.2020
//! gamut diagram, ΔE2000 patch table) plus per-patch CSV and JSON report exporters.

use achroma_color::{
    DISPLAY_P3_PRIMARIES, GamutMetrics, REC2020_PRIMARIES, SRGB_PRIMARIES, VerificationReport, Xy,
};

pub struct HtmlReportInput<'a> {
    pub title: &'a str,
    pub display_name: &'a str,
    pub instrument_name: &'a str,
    pub timestamp_utc: &'a str,
    pub white_point_cct_k: f64,
    pub luminance_nits: f64,
    pub measured_primaries: [Xy; 3],
    pub gamut: GamutMetrics,
    pub verification: &'a VerificationReport,
}

/// Renders a standalone offline HTML5 report suitable for client sign-off, printing, and archival.
pub fn render_self_contained_html_report(input: &HtmlReportInput<'_>) -> String {
    let cie_svg = render_inline_cie_svg(input.measured_primaries);
    let std_label = input.verification.standard.label();
    let status_badge = if input.verification.passed {
        format!(
            "<span class=\"badge pass\">PASS · {}</span>",
            escape_html(std_label)
        )
    } else {
        format!(
            "<span class=\"badge fail\">FAIL · {}</span>",
            escape_html(std_label)
        )
    };

    let mut rows_html = String::new();
    for p in &input.verification.patches {
        let cls = if p.delta_e_2000 <= 1.0 {
            "ok"
        } else if p.delta_e_2000 <= 2.5 {
            "warn"
        } else {
            "bad"
        };
        rows_html.push_str(&format!(
            "<tr><td>{id}</td>\
             <td><span class=\"sw\" style=\"background:rgb({tr},{tg},{tb})\"></span>\
             <span class=\"sw\" style=\"background:rgb({mr},{mg},{mb})\"></span></td>\
             <td class=\"num\">{tl:.2}, {ta:.2}, {tb_l:.2}</td>\
             <td class=\"num\">{ml:.2}, {ma:.2}, {mb_l:.2}</td>\
             <td class=\"num {cls}\">{de:.2}</td></tr>\n",
            id = escape_html(&p.id),
            tr = p.target_rgb[0],
            tg = p.target_rgb[1],
            tb = p.target_rgb[2],
            mr = p.measured_rgb[0],
            mg = p.measured_rgb[1],
            mb = p.measured_rgb[2],
            tl = p.target_lab.l,
            ta = p.target_lab.a,
            tb_l = p.target_lab.b,
            ml = p.measured_lab.l,
            ma = p.measured_lab.a,
            mb_l = p.measured_lab.b,
            cls = cls,
            de = p.delta_e_2000,
        ));
    }

    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\"/>\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\n\
<title>{title}</title>\n\
<style>\n\
:root{{--bg:#1c1c1c;--card:#262626;--line:#383838;--fg:#dcdcdc;--muted:#9e9e9e;--ok:#5cb85c;--warn:#d9a84e;--bad:#d9534f}}\n\
@media print{{:root{{--bg:#ffffff;--card:#ffffff;--line:#d4d4d4;--fg:#1a1a1a;--muted:#555555;--ok:#1f7a38;--warn:#9a6700;--bad:#b91c1c}}body{{padding:0}}}}\n\
*{{box-sizing:border-box}}body{{margin:0;padding:28px;background:var(--bg);color:var(--fg);font:13px/1.5 system-ui,-apple-system,Segoe UI,sans-serif}}\n\
.wrap{{max-width:940px;margin:0 auto}}h1{{font-size:20px;margin:0 0 4px}}h2{{font-size:14px;margin:0 0 10px;color:var(--fg)}}\n\
.meta{{color:var(--muted);margin-bottom:18px}}.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:10px;margin-bottom:16px}}\n\
.card{{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:14px;break-inside:avoid}}\n\
.k{{color:var(--muted);font-size:11px;text-transform:uppercase;letter-spacing:.04em}}.v{{font-size:19px;font-variant-numeric:tabular-nums;margin-top:4px}}\n\
.badge{{display:inline-block;padding:2px 8px;border-radius:4px;font-size:11px;font-weight:600;margin-left:8px}}\n\
.pass{{background:#243824;color:#8ad88a}}.fail{{background:#3b2222;color:#f08a8a}}\n\
table{{width:100%;border-collapse:collapse;font-size:12px}}th,td{{padding:7px 8px;border-bottom:1px solid var(--line);text-align:left}}\n\
th{{color:var(--muted);font-weight:600}}.num{{font-variant-numeric:tabular-nums;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}}\n\
.sw{{display:inline-block;width:22px;height:14px;vertical-align:middle;border:1px solid #444}}.ok{{color:var(--ok)}}.warn{{color:var(--warn)}}.bad{{color:var(--bad)}}\n\
</style>\n\
</head>\n\
<body>\n\
<div class=\"wrap\">\n\
  <h1>{title} {status_badge}</h1>\n\
  <div class=\"meta\">{display} · {instrument} · {ts}</div>\n\
  <div class=\"grid\">\n\
    <div class=\"card\"><div class=\"k\">White Point / Luminance</div><div class=\"v\">{cct} · {nits}</div></div>\n\
    <div class=\"card\"><div class=\"k\">ΔE2000 Mean / P95 / RMS</div><div class=\"v\">{mean:.2} / {p95:.2} / {rms:.2}</div></div>\n\
    <div class=\"card\"><div class=\"k\">ΔE2000 Max ({worst}) · Gray ΔC</div><div class=\"v\">{max:.2} · {gray:.2}</div></div>\n\
    <div class=\"card\"><div class=\"k\">Gamut Coverage</div><div class=\"v\">{srgb:.1}% sRGB · {p3:.1}% P3 · {adobe:.1}% AdobeRGB</div></div>\n\
  </div>\n\
  <div class=\"card\" style=\"margin-bottom:16px\">\n\
    <h2>CIE 1931 xy Chromaticity (Device vs sRGB / Display P3 / Rec.2020)</h2>\n\
    {cie_svg}\n\
  </div>\n\
  <div class=\"card\">\n\
    <h2>Verification Patch Breakdown (Sorted by ΔE2000)</h2>\n\
    <table>\n\
      <thead><tr><th>Patch</th><th>Target / Measured</th><th>Target Lab (D50)</th><th>Measured Lab (D50)</th><th>ΔE2000</th></tr></thead>\n\
      <tbody>\n{rows_html}</tbody>\n\
    </table>\n\
  </div>\n\
</div>\n\
</body>\n\
</html>\n",
        title = escape_html(input.title),
        status_badge = status_badge,
        display = escape_html(input.display_name),
        instrument = escape_html(input.instrument_name),
        ts = escape_html(input.timestamp_utc),
        cct = if input.white_point_cct_k > 0.0 {
            format!("{:.0} K", input.white_point_cct_k)
        } else {
            "—".into()
        },
        nits = if input.luminance_nits > 0.0 {
            format!("{:.1} cd/m²", input.luminance_nits)
        } else {
            "—".into()
        },
        mean = input.verification.mean_de,
        p95 = input.verification.p95_de,
        rms = input.verification.rms_de,
        max = input.verification.max_de,
        gray = input.verification.gray_max_dc,
        worst = escape_html(&input.verification.worst_patch_id),
        srgb = input.gamut.srgb_coverage_pct,
        p3 = input.gamut.p3_coverage_pct,
        adobe = input.gamut.adobe_rgb_coverage_pct,
        cie_svg = cie_svg,
        rows_html = rows_html,
    )
}

/// Exports detailed per-patch verification results as RFC 4180 CSV.
pub fn render_verification_csv(report: &VerificationReport) -> String {
    let mut out = String::from(
        "patch_id,target_l,target_a,target_b,measured_l,measured_a,measured_b,delta_e_2000\n",
    );
    for p in &report.patches {
        let id = p.id.replace(['"', '\r', '\n'], " ");
        let safe_id = if id.starts_with(['=', '+', '-', '@', '\t']) {
            format!("'{id}")
        } else {
            id
        };
        out.push_str(&format!(
            "\"{safe_id}\",{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.4}\n",
            p.target_lab.l,
            p.target_lab.a,
            p.target_lab.b,
            p.measured_lab.l,
            p.measured_lab.a,
            p.measured_lab.b,
            p.delta_e_2000
        ));
    }
    out
}

/// Exports machine-readable JSON verification report.
pub fn render_verification_json(report: &VerificationReport) -> String {
    serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_owned())
}

const SPECTRAL_LOCUS: &[(f64, f64)] = &[
    (0.1741, 0.0050),
    (0.1738, 0.0049),
    (0.1669, 0.0086),
    (0.1440, 0.0297),
    (0.0913, 0.1327),
    (0.0082, 0.5384),
    (0.0743, 0.8338),
    (0.2296, 0.7543),
    (0.4441, 0.5547),
    (0.6270, 0.3725),
    (0.7006, 0.2993),
    (0.7347, 0.2653),
];

fn render_inline_cie_svg(device: [Xy; 3]) -> String {
    let w = 420.0_f64;
    let h = 280.0_f64;
    let pad = 22.0_f64;
    let map = |xy: Xy| -> String {
        let px = pad + (xy.x / 0.8) * (w - pad * 2.0);
        let py = h - pad - (xy.y / 0.9) * (h - pad * 2.0);
        format!("{px:.1},{py:.1}")
    };
    let locus_pts = SPECTRAL_LOCUS
        .iter()
        .map(|&(x, y)| map(Xy { x, y }))
        .collect::<Vec<_>>()
        .join(" ");
    let srgb_pts = SRGB_PRIMARIES.map(map).join(" ");
    let p3_pts = DISPLAY_P3_PRIMARIES.map(map).join(" ");
    let r2020_pts = REC2020_PRIMARIES.map(map).join(" ");
    let dev_pts = device.map(map).join(" ");
    let d65_x = pad + (0.3127 / 0.8) * (w - pad * 2.0);
    let d65_y = h - pad - (0.3290 / 0.9) * (h - pad * 2.0);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 420 280\" width=\"420\" height=\"280\" style=\"background:#1a1a1a;border-radius:6px\">\
         <polygon points=\"{locus_pts}\" fill=\"rgba(255,255,255,0.03)\" stroke=\"#4f4f4f\" stroke-width=\"1\"/>\
         <polygon points=\"{r2020_pts}\" fill=\"none\" stroke=\"#565656\" stroke-width=\"1\" stroke-dasharray=\"2,3\"/>\
         <polygon points=\"{p3_pts}\" fill=\"none\" stroke=\"#6c8ebf\" stroke-width=\"1.2\" stroke-dasharray=\"5,3\"/>\
         <polygon points=\"{srgb_pts}\" fill=\"none\" stroke=\"#8e8e8e\" stroke-width=\"1.3\" stroke-dasharray=\"4,3\"/>\
         <polygon points=\"{dev_pts}\" fill=\"rgba(220,220,220,0.10)\" stroke=\"#ececec\" stroke-width=\"2\"/>\
         <circle cx=\"{d65_x:.1}\" cy=\"{d65_y:.1}\" r=\"3.2\" fill=\"#e8e8e8\"/>\
         <text x=\"398\" y=\"22\" text-anchor=\"end\" fill=\"#9e9e9e\" font-size=\"10\" font-family=\"sans-serif\">Solid: Device · Blue: P3 · Gray: sRGB</text>\
         </svg>"
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use achroma_color::{DISPLAY_P3_PRIMARIES, Lab, compute_gamut_metrics, evaluate_verification};

    #[test]
    fn renders_offline_html_report_with_inline_svg() {
        let samples = vec![(
            "D01".into(),
            [115, 82, 68],
            [116, 82, 68],
            Lab {
                l: 38.0,
                a: 13.5,
                b: 14.0,
            },
            Lab {
                l: 38.1,
                a: 13.6,
                b: 14.1,
            },
        )];
        let report = evaluate_verification(&samples, 1.5, 3.0);
        let html = render_self_contained_html_report(&HtmlReportInput {
            title: "Achroma Verification Report",
            display_name: "DELL U2723QE",
            instrument_name: "i1DisplayPro",
            timestamp_utc: "2026-12-27T02:00:00Z",
            white_point_cct_k: 6504.0,
            luminance_nits: 120.0,
            measured_primaries: DISPLAY_P3_PRIMARIES,
            gamut: compute_gamut_metrics(&DISPLAY_P3_PRIMARIES),
            verification: &report,
        });
        assert!(html.contains("<!doctype html>"));
        assert!(html.contains("<svg "));
        assert!(html.contains("DELL U2723QE"));
        assert!(html.contains("PASS"));
    }
}
