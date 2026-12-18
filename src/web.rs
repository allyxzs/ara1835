use std::io::{Read, Write};
use std::net::TcpListener;
use crate::core;
use crate::json::{obj, parse, Value};
use crate::pagina;

pub fn health() -> String {
    obj(vec![("ok", Value::Bool(true)), ("agente", Value::Str(core::AGENT.into())),
             ("porta", Value::Num(core::PORT as f64))]).to_json()
}
pub fn demo_json() -> String {
    obj(vec![("input", core::demo_input()), ("plan", core::demo_plan().to_value())]).to_json()
}
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina::page()),
        ("GET", "/api/health") => (200, "application/json", health()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/plan") => match parse(body).and_then(|v| core::plan(&v)) {
            Ok(p) => (200, "application/json", p.to_value().to_json()),
            Err(e) => (400, "application/json", obj(vec![("error", Value::Str(e))]).to_json()),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}
pub fn serve() {
    let addr = format!("127.0.0.1:{}", core::PORT);
    let listener = TcpListener::bind(&addr).expect("bind 127.0.0.1");
    println!("ARA {} {} — http://{}", core::NUM, core::NAME, addr);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("").to_string();
            let mut line = head.lines().next().unwrap_or("").split_whitespace();
            let method = line.next().unwrap_or("GET");
            let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let (code, ctype, payload) = handle(method, path, &body);
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                code, ctype, payload.len(), payload);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
