use crate::core::Plan;
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;") }
pub fn grafico(p: &Plan) -> String {
    let (w, row) = (760, 44);
    let h = 90 + row * p.stops.len() as i64 + 30;
    let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" font-family=\"sans-serif\">\n<rect width=\"{}\" height=\"{}\" fill=\"#0b0f17\"/>\n<text x=\"28\" y=\"42\" fill=\"#f1f5f9\" font-size=\"22\" font-weight=\"bold\">ARA {} — per-stop score</text>\n",
        w, h, w, h, crate::core::NUM);
    for (i, s) in p.stops.iter().enumerate() {
        let y = 70 + row * i as i64;
        let bw = (s.score.max(0.0).min(100.0) * 3.6) as i64;
        let name: String = s.name.chars().take(28).collect();
        o.push_str(&format!("<text x=\"28\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"14\">{}</text>\n<rect x=\"300\" y=\"{}\" width=\"360\" height=\"18\" rx=\"9\" fill=\"#ffffff22\"/>\n<rect x=\"300\" y=\"{}\" width=\"{}\" height=\"18\" rx=\"9\" fill=\"{}\"/>\n<text x=\"672\" y=\"{}\" fill=\"#f1f5f9\" font-size=\"15\" font-weight=\"bold\">{:.0}</text>\n",
            y + 15, esc(&name), y, y, bw, crate::core::ACCENT, y + 15, s.score));
    }
    o.push_str("</svg>\n");
    o
}
