
// Bouldering project planner core: send/flash rates, skin-load index.
#[derive(Clone, Debug)]
pub struct Problem { pub v: f64, pub attempts: f64, pub sent: bool, pub flash: bool, pub sessions: f64 }
#[derive(Clone, Debug)]
pub struct Metric { pub k: &'static str, pub v: f64, pub suffix: &'static str }
#[derive(Clone, Debug)]
pub struct Result_ { pub metrics: Vec<Metric>, pub details: Vec<(&'static str, String)>, pub verdict: &'static str }

pub fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn demo() -> Vec<Problem> {
    vec![
        Problem { v: 5.0, attempts: 14.0, sent: true, flash: false, sessions: 3.0 },
        Problem { v: 3.0, attempts: 1.0, sent: true, flash: true, sessions: 1.0 },
        Problem { v: 6.0, attempts: 22.0, sent: false, flash: false, sessions: 4.0 },
        Problem { v: 4.0, attempts: 3.0, sent: true, flash: false, sessions: 1.0 },
        Problem { v: 5.0, attempts: 8.0, sent: true, flash: false, sessions: 2.0 },
        Problem { v: 7.0, attempts: 18.0, sent: false, flash: false, sessions: 3.0 },
        Problem { v: 2.0, attempts: 1.0, sent: true, flash: true, sessions: 1.0 },
    ]
}
pub fn analyze(problems: &[Problem]) -> std::result::Result<Result_, String> {
    if problems.is_empty() { return Err("problems must be a non-empty array".into()); }
    for p in problems {
        if p.v < 0.0 || p.attempts < 1.0 || p.sessions < 1.0 {
            return Err("each problem needs v>=0, attempts>=1, sessions>=1".into());
        }
        if p.flash && !p.sent { return Err("a flash is also a send".into()); }
    }
    let sent: Vec<&Problem> = problems.iter().filter(|p| p.sent).collect();
    let flashes = problems.iter().filter(|p| p.flash).count();
    let hardest = sent.iter().map(|p| p.v).fold(0.0_f64, f64::max);
    let total_attempts: f64 = problems.iter().map(|p| p.attempts).sum();
    // Skin load: attempts at (or above) the hardest sent grade weigh double.
    let skin: f64 = problems.iter().map(|p| if p.v >= hardest && hardest > 0.0 { p.attempts * 2.0 } else { p.attempts }).sum();
    let open_top = problems.iter().any(|p| !p.sent && p.v >= hardest);
    let verdict = if skin >= 70.0 { "rest_skin" } else if open_top { "project_push" } else { "volume" };
    Ok(Result_ { verdict,
        metrics: vec![
            Metric { k: "m1", v: problems.len() as f64, suffix: "" },
            Metric { k: "m2", v: r2(sent.len() as f64 / problems.len() as f64 * 100.0), suffix: "%" },
            Metric { k: "m3", v: r2(flashes as f64 / problems.len() as f64 * 100.0), suffix: "%" },
            Metric { k: "m4", v: hardest, suffix: "" },
            Metric { k: "m5", v: total_attempts, suffix: "" },
            Metric { k: "m6", v: skin, suffix: "" }],
        details: vec![("d1", sent.len().to_string()),
                      ("d2", (problems.len() - sent.len()).to_string()),
                      ("d3", r2(total_attempts / problems.len() as f64).to_string())] })
}
pub fn result_json(r: &Result_) -> String {
    let metrics: Vec<String> = r.metrics.iter()
        .map(|m| format!("{{\"k\":\"{}\",\"v\":{},\"suffix\":\"{}\"}}", m.k, fmt_num(m.v), m.suffix)).collect();
    let details: Vec<String> = r.details.iter()
        .map(|(k, v)| format!("{{\"k\":\"{}\",\"v\":\"{}\"}}", k, v)).collect();
    format!("{{\"metrics\":[{}],\"details\":[{}],\"verdict\":\"{}\"}}",
            metrics.join(","), details.join(","), r.verdict)
}
pub fn fmt_num(x: f64) -> String {
    if x == x.trunc() { format!("{}", x as i64) } else { format!("{}", r2(x)) }
}
// Minimal JSON reader for the documented input shape (zero crates).
pub fn parse_problems(text: &str) -> std::result::Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    for chunk in text.split('{').skip(1) {
        if !chunk.contains("\"v\"") { continue; }
        let num = |key: &str| -> f64 {
            let pat = format!("\"{}\"", key);
            chunk.find(&pat).and_then(|i| chunk[i + pat.len()..].find(':').map(|j| i + pat.len() + j + 1))
                .map(|s| chunk[s..].trim_start().chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                    .collect::<String>().parse().unwrap_or(0.0)).unwrap_or(0.0)
        };
        let boolean = |key: &str| -> bool {
            let pat = format!("\"{}\"", key);
            chunk.find(&pat).and_then(|i| chunk[i + pat.len()..].find(':').map(|j| i + pat.len() + j + 1))
                .map(|s| chunk[s..].trim_start().starts_with("true")).unwrap_or(false)
        };
        out.push(Problem { v: num("v"), attempts: num("attempts"), sent: boolean("sent"),
                           flash: boolean("flash"), sessions: num("sessions") });
    }
    if out.is_empty() { Err("no problems found in JSON".into()) } else { Ok(out) }
}
