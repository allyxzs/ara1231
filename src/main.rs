use ara1231::json::{obj, parse, Json};
use ara1231::nucleo::{demo, diagnose, grafico_svg, DEMO_JSON};
use ara1231::web::PAGINA;
use std::io::{Read, Write};
use std::net::TcpListener;
const PORTA: u16 = 12310;
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" {
            if i + 1 >= raw.len() || !["en", "pt", "es"].contains(&raw[i + 1].as_str()) { eprintln!("--lang must be en|pt|es"); std::process::exit(2); }
            i += 2;
        } else { args.push(raw[i].clone()); i += 1; }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1231 1.0.0"),
            "demo" => println!("{}", demo().to_string_pretty()),
            "diagnose" => { let path = args.get(1).ok_or("usage: diagnose <file.json>")?;
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                println!("{}", diagnose(&parse(&text)?)?.to_string_pretty()); }
            "grafico" => { let svg = grafico_svg();
                if let Some(path) = args.get(1) { std::fs::write(path, svg).map_err(|e| e.to_string())?; } else { print!("{}", svg); } }
            "serve" => serve()?,
            _ => { eprintln!("usage: demo | diagnose <file.json> | grafico [path] | serve | --version [--lang en|pt|es]"); std::process::exit(2); }
        }
        Ok(())
    })();
    if let Err(e) = result { eprintln!("{}", e); std::process::exit(1); }
}
fn serve() -> Result<(), String> {
    let porta: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(PORTA);
    let listener = TcpListener::bind(("127.0.0.1", porta)).map_err(|e| e.to_string())?;
    println!("ARA 1231 at http://127.0.0.1:{}", porta);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { std::thread::spawn(move || handle(&mut s, porta)); }
    }
    Ok(())
}
fn reply(s: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(s, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", status, ctype, body.len(), body);
}
fn handle(s: &mut std::net::TcpStream, porta: u16) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 8192];
    let mut header_end = None; let mut content_len = 0usize;
    loop {
        match s.read(&mut chunk) { Ok(0) => break, Ok(m) => { buf.extend_from_slice(&chunk[..m]);
            if header_end.is_none() {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                    for line in head.lines() { if let Some(v) = line.strip_prefix("content-length:") { content_len = v.trim().parse().unwrap_or(0); } }
                }
            }
            if let Some(he) = header_end { if buf.len() >= he + content_len { break; } }
            if buf.len() > 1_100_000 { break; }
        } Err(_) => break }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or(""); let path = line.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => reply(s, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => reply(s, 200, "application/json", &obj(vec![("ok", Json::Bool(true)), ("agente", Json::Str("ara1231".into())), ("porta", Json::Num(porta as f64))]).to_string_pretty()),
        ("GET", "/api/demo") => reply(s, 200, "application/json", &obj(vec![("input", parse(DEMO_JSON).unwrap()), ("result", demo())]).to_string_pretty()),
        ("POST", "/api/diagnose") => match parse(body).and_then(|j| diagnose(&j)) {
            Ok(v) => reply(s, 200, "application/json", &v.to_string_pretty()),
            Err(e) => reply(s, 400, "application/json", &obj(vec![("error", Json::Str(e))]).to_string_pretty()),
        },
        _ => reply(s, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}
