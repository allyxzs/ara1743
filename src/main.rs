
use ara1743::grafico::{grafico_svg, LABELS};
use ara1743::nucleo::{analyze, demo, fmt_num, parse_problems, result_json, Result_};
use ara1743::web::{dict_value, PAGINA_HTML};
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(result: &Result_, lang: &str) {
    println!("ARA 1743 Bouldering Project Planner — {}", dict_value(lang, "slogan"));
    for (i, m) in result.metrics.iter().enumerate() {
        println!("{}: {}{}", LABELS[i], fmt_num(m.v), m.suffix);
    }
    println!("verdict: {} — {}", result.verdict, dict_value(lang, &format!("v_{}", result.verdict)));
    println!("{}", dict_value(lang, "note"));
}

fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17430")?;
    println!("ARA 1743 Bouldering Project Planner at http://127.0.0.1:17430");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { let _ = handle(&mut s); }
    }
    Ok(())
}

fn handle(stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 65536];
    let read = stream.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..read]).to_string();
    let (code, ctype, body) = if req.starts_with("GET / ") {
        (200, "text/html; charset=utf-8", PAGINA_HTML.to_string())
    } else if req.starts_with("GET /api/health") {
        (200, "application/json", "{\"ok\":true,\"agente\":\"ara1743\",\"porta\":17430}".to_string())
    } else if req.starts_with("GET /api/demo") {
        (200, "application/json", result_json(&analyze(&demo()).unwrap()))
    } else if req.starts_with("POST /api/plan") {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match parse_problems(body).and_then(|p| analyze(&p)) {
            Ok(r) => (200, "application/json", result_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        }
    } else {
        (404, "application/json", "{\"error\":\"not found\"}".to_string())
    };
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
           status, ctype, body.len(), body)
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() { lang = raw[i + 1].clone(); i += 2; }
        else { args.push(raw[i].clone()); i += 1; }
    }
    if !["en", "pt", "es"].contains(&lang.as_str()) {
        eprintln!("--lang must be en|pt|es"); std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = |r: std::result::Result<Result_, String>| match r {
        Ok(result) => show(&result, &lang),
        Err(e) => { eprintln!("{}", e); std::process::exit(1); }
    };
    match cmd {
        "--version" => println!("ara1743 1.0.0"),
        "demo" => { println!("demo (fictional data, 2026-12-18)"); run(analyze(&demo())); }
        "plan" => {
            let Some(file) = args.get(1) else {
                eprintln!("usage: ara1743 plan <file.json>"); std::process::exit(2);
            };
            match std::fs::read_to_string(file) {
                Ok(text) => run(parse_problems(&text).and_then(|p| analyze(&p))),
                Err(e) => { eprintln!("{}", e); std::process::exit(1); }
            }
        }
        "grafico" => {
            let svg = grafico_svg(&analyze(&demo()).unwrap());
            if let Some(path) = args.get(1) {
                if let Err(e) = std::fs::write(path, svg) { eprintln!("{}", e); std::process::exit(1); }
            } else { print!("{}", svg); }
        }
        "serve" => if let Err(e) = serve() { eprintln!("{}", e); std::process::exit(1); },
        _ => {
            eprintln!("usage: ara1743 demo|plan <file.json>|grafico [path]|serve|--version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
