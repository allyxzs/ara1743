
use ara1743::grafico::grafico_svg;
use ara1743::nucleo::{analyze, demo, parse_problems, result_json};
use ara1743::web::{dict_value, DICIONARIOS_JSON, PAGINA_HTML};

#[test]
fn demo_values() {
    let r = analyze(&demo()).unwrap();
    let vals: Vec<f64> = r.metrics.iter().map(|m| m.v).collect();
    assert_eq!(vals, vec![7.0, 71.43, 28.57, 5.0, 67.0, 129.0]);
    assert_eq!(r.verdict, "rest_skin");
    assert_eq!(r.details[0].1, "5");
}
#[test]
fn volume_when_all_sent_and_fresh() {
    let mut p = demo();
    for x in p.iter_mut() { x.sent = true; x.attempts = 1.0; }
    assert_eq!(analyze(&p).unwrap().verdict, "volume");
}
#[test]
fn invalid_inputs() {
    assert!(analyze(&[]).is_err());
    assert!(parse_problems("{}").is_err());
}
#[test]
fn parses_example_json_shape() {
    let text = r#"{"problems":[{"name":"A","v":4,"attempts":3,"sent":true,"flash":false,"sessions":1},{"name":"B","v":6,"attempts":9,"sent":false,"flash":false,"sessions":2}]}"#;
    let p = parse_problems(text).unwrap();
    assert_eq!(p.len(), 2);
    assert!(p[0].sent && !p[1].sent && !p[0].flash);
    let r = analyze(&p).unwrap();
    assert_eq!(r.metrics[3].v, 4.0);
    assert!(result_json(&r).contains("\"verdict\""));
}
#[test]
fn grafico_deterministic() {
    let r = analyze(&demo()).unwrap();
    assert_eq!(grafico_svg(&r), grafico_svg(&r));
    assert!(grafico_svg(&r).contains("#f472b6"));
}
fn keys_of(lang: &str) -> Vec<String> {
    let marker = format!("\"{}\": {{", lang);
    let seg = DICIONARIOS_JSON.split(&marker).nth(1).unwrap();
    let seg = seg.split("}, \"").next().unwrap_or(seg);
    let mut keys = Vec::new();
    let mut rest = seg;
    while let Some(i) = rest.find("\": \"") {
        let before = &rest[..i];
        if let Some(j) = before.rfind('"') { keys.push(before[j + 1..].to_string()); }
        rest = &rest[i + 4..];
    }
    keys.sort(); keys.dedup(); keys
}
#[test]
fn i18n_same_keys_and_page() {
    assert_eq!(keys_of("pt"), keys_of("en"));
    assert_eq!(keys_of("es"), keys_of("en"));
    assert!(!dict_value("pt", "slogan").is_empty());
    assert!(!dict_value("es", "v_rest_skin").is_empty());
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem(\"ara1743-lang\") || \"en\"",
                 "localStorage.setItem(\"ara1743-lang\"", "<html lang=\"en\">",
                 "document.documentElement.lang"] {
        assert!(PAGINA_HTML.contains(frag), "page missing {}", frag);
    }
    assert!(!PAGINA_HTML.contains("https://"), "no external resources");
}
#[test]
fn readmes_link_each_other() {
    let files = ["README.md", "README.pt-BR.md", "README.es.md"];
    for f in files {
        let text = std::fs::read_to_string(f).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in files {
            if other != f { assert!(head.contains(other), "{} must link {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:17430"));
    }
}
