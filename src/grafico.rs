use crate::nucleo::{analyze, Bridge};

/// Vibration bars per bridge, deterministic byte-for-byte.
pub fn chart_svg(bridges: &[Bridge]) -> String {
    let s = analyze(bridges).expect("demo bridges are valid");
    let colors = |st: &str| match st {
        "critical" => "#ff5a5a",
        "alert" => "#ffb340",
        "attention" => "#facc15",
        _ => "#34d399",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Bridge vibration by bridge\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#0a1420\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eaf4ff\">ARA 1075 — Bridge vibration (mm/s)</text>\n");
    for (i, r) in s.reports.iter().enumerate() {
        let y = 86 + i * 64;
        let w = (r.vibration_mm_s / 10.0 * 480.0).min(480.0);
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#bcd9f5\">{}</text>", y + 22, r.name));
        out.push_str(&format!("<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>", y, w, colors(r.status)));
        out.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} {}</text>\n", 262.0 + w, y + 22, r.vibration_mm_s, r.status));
    }
    out.push_str("</svg>\n");
    out
}
