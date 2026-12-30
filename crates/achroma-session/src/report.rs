//! Self-contained single-file HTML verification report generator (zero external assets,
//! neutral-gray typography, inline SVG CIE 1931 gamut diagram & ΔE2000 patch table).

use achroma_color::{GamutMetrics, SRGB_PRIMARIES, VerificationReport, Xy};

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

/// Renders a standalone offline HTML5 report suitable for client sign-off and archival.
pub fn render_self_contained_html_report(input: &HtmlReportInput<'_>) -> String {
    let cie_svg = render_inline_cie_svg(input.measured_primaries);
    let status_badge = if input.verification.passed {
        "<span class=\"badge pass\">PASS</span>"
    } else {
        "<span class=\"badge fail\">FAIL</span>"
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
*{{box-sizing:border-box}}body{{margin:0;padding:28px;background:var(--bg);color:var(--fg);font:13px/1.5 system-ui,-apple-system,Segoe UI,sans-serif}}\n\
.wrap{{max-width:940px;margin:0 auto}}h1{{font-size:20px;margin:0 0 4px}}h2{{font-size:14px;margin:0 0 10px;color:var(--fg)}}\n\
.meta{{color:var(--muted);margin-bottom:18px}}.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:10px;margin-bottom:16px}}\n\
.card{{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:14px}}\n\
.k{{color:var(--muted);font-size:11px;text-transform:uppercase;letter-spacing:.04em}}.v{{font-size:20px;font-variant-numeric:tabular-nums;margin-top:4px}}\n\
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
    <div class=\"card\"><div class=\"k\">ΔE2000 Mean / 95th</div><div class=\"v\">{mean:.2} / {p95:.2}</div></div>\n\
    <div class=\"card\"><div class=\"k\">ΔE2000 Max ({worst})</div><div class=\"v\">{max:.2}</div></div>\n\
    <div class=\"card\"><div class=\"k\">Gamut Coverage</div><div class=\"v\">{srgb:.1}% sRGB · {p3:.1}% P3</div></div>\n\
  </div>\n\
  <div class=\"card\" style=\"margin-bottom:16px\">\n\
    <h2>CIE 1931 xy Chromaticity (Device vs sRGB)</h2>\n\
    {cie_svg}\n\
  </div>\n\
  <div class=\"card\">\n\
    <h2>Verification Patch Breakdown (Sorted by ΔE2000)</h2>\n\
    <table>\n\
      <thead><tr><th>Patch</th><th>Target / Measured</th><th>Target Lab</th><th>Measured Lab</th><th>ΔE2000</th></tr></thead>\n\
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
        max = input.verification.max_de,
        worst = escape_html(&input.verification.worst_patch_id),
        srgb = input.gamut.srgb_coverage_pct,
        p3 = input.gamut.p3_coverage_pct,
        cie_svg = cie_svg,
        rows_html = rows_html,
    )
}

fn render_inline_cie_svg(device: [Xy; 3]) -> String {
    let w = 360.0_f64;
    let h = 240.0_f64;
    let pad = 18.0_f64;
    let map = |xy: Xy| -> String {
        let px = pad + (xy.x / 0.8) * (w - pad * 2.0);
        let py = h - pad - (xy.y / 0.9) * (h - pad * 2.0);
        format!("{px:.1},{py:.1}")
    };
    let srgb_pts = SRGB_PRIMARIES.map(map).join(" ");
    let dev_pts = device.map(map).join(" ");
    let d65_x = pad + (0.3127 / 0.8) * (w - pad * 2.0);
    let d65_y = h - pad - (0.3290 / 0.9) * (h - pad * 2.0);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 360 240\" width=\"360\" height=\"240\" style=\"background:#1a1a1a;border-radius:6px\">\
         <polygon points=\"{srgb_pts}\" fill=\"none\" stroke=\"#7c7c7c\" stroke-width=\"1.4\" stroke-dasharray=\"4,3\"/>\
         <polygon points=\"{dev_pts}\" fill=\"rgba(220,220,220,0.08)\" stroke=\"#dcdcdc\" stroke-width=\"2\"/>\
         <circle cx=\"{d65_x:.1}\" cy=\"{d65_y:.1}\" r=\"3.2\" fill=\"#e8e8e8\"/>\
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
