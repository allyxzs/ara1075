use ara1075::grafico::chart_svg;
use ara1075::json::parse_bridges;
use ara1075::nucleo::{analyze, demo_bridges, summary_json, Summary};
use ara1075::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1075 — Monitor de Pontes (demo, 2026-12-17)",
        "es" => "ARA 1075 — Monitor de Puentes (demo, 2026-12-17)",
        _ => "ARA 1075 — Bridge Monitor (demo, 2026-12-17)",
    };
    println!("{}", title);
    for r in &s.reports {
        println!("- {:<18} span {:>5.0} m  vibration {:>4.1} mm/s  load {:>4.0}%  inspection {:>4.0}d  {}",
            r.name, r.span_m, r.vibration_mm_s, r.load_pct, r.inspection_days_ago, r.status);
    }
    println!("{} bridges · mean vibration {:.2} mm/s · max load {:.0}% · {} alerts · worst {}",
        s.count, s.mean_vibration_mm_s, s.max_load_pct, s.alert_count, s.worst);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10750").expect("bind 127.0.0.1:10750");
    println!("ARA 1075 Bridge Monitor at http://127.0.0.1:10750");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1075\",\"porta\":10750}");
        } else if first.starts_with("GET /api/demo") {
            let s = analyze(&demo_bridges()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/analyze") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_bridges(body).and_then(|b| analyze(&b)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1075 1.0.0"),
        "demo" => show(&analyze(&demo_bridges()).unwrap(), lang),
        "analyze" | "analisar" => {
            let path = args.get(1).expect("usage: ara1075 analyze exemplo/pontes.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let bridges = parse_bridges(&raw).expect("parse bridges");
            show(&analyze(&bridges).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_bridges())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | analyze <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
