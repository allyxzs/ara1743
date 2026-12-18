
use crate::nucleo::{fmt_num, Result_};
pub const LABELS: [&str; 6] = ["Problems", "Send rate %", "Flash rate %", "Hardest sent (V)", "Total attempts", "Skin load index"];
pub fn grafico_svg(result: &Result_) -> String {
    let max = result.metrics.iter().map(|m| m.v.abs()).fold(1.0_f64, f64::max);
    let h = 64 + result.metrics.len() * 44 + 24;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"{}\" viewBox=\"0 0 800 {}\">", h, h);
    s += &format!("<rect width=\"800\" height=\"{}\" fill=\"#0a0e16\"/>", h);
    s += "<text x=\"24\" y=\"38\" fill=\"#f4f7fb\" font-size=\"20\" font-weight=\"bold\">ARA 1743 · Bouldering Project Planner — demo</text>";
    for (i, m) in result.metrics.iter().enumerate() {
        let y = 64 + i * 44;
        let w = m.v.abs() / max * 420.0;
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"14\">{}</text>", y + 16, LABELS[i]);
        s += &format!("<rect x=\"270\" y=\"{}\" width=\"420\" height=\"20\" rx=\"10\" fill=\"#232b3d\"/>", y);
        s += &format!("<rect x=\"270\" y=\"{}\" width=\"{:.2}\" height=\"20\" rx=\"10\" fill=\"#f472b6\"/>", y, w);
        s += &format!("<text x=\"700\" y=\"{}\" fill=\"#f4f7fb\" font-size=\"14\">{}{}</text>", y + 16, fmt_num(m.v), m.suffix);
    }
    s + "</svg>\n"
}
