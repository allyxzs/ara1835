use std::process::ExitCode;
use ara1835::{core, grafico, json, web};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut clean: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" {
            match args.get(i + 1).map(|s| s.as_str()) {
                Some("en") | Some("pt") | Some("es") => i += 2,
                _ => { eprintln!("--lang must be en, pt or es"); return ExitCode::from(2); }
            }
        } else { clean.push(args[i].clone()); i += 1; }
    }
    match clean.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1835 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print!("{}", core::demo_plan().demo_text()); ExitCode::SUCCESS }
        Some("comfort") => {
            let Some(path) = clean.get(1) else { eprintln!("usage: ara1835 comfort <file.json> [--json]"); return ExitCode::from(2); };
            let text = match std::fs::read_to_string(path) { Ok(t) => t, Err(e) => { eprintln!("{}", e); return ExitCode::from(2); } };
            match json::parse(&text).and_then(|v| core::plan(&v)) {
                Ok(p) => {
                    if clean.iter().any(|x| x == "--json") { println!("{}", p.to_value().to_json()); }
                    else { print!("{}", p.demo_text()); }
                    ExitCode::SUCCESS
                }
                Err(e) => { eprintln!("error: {}", e); ExitCode::from(2) }
            }
        }
        Some("grafico") => {
            let path = clean.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match std::fs::write(&path, grafico::grafico(&core::demo_plan())) {
                Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{}", e); ExitCode::from(2) }
            }
        }
        Some("serve") => { web::serve(); ExitCode::SUCCESS }
        _ => { eprintln!("usage: ara1835 demo | comfort <file.json> [--json] | grafico [path] | serve | --version [--lang en|pt|es]"); ExitCode::from(2) }
    }
}
