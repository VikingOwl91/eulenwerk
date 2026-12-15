use std::path::{Path, PathBuf};
use std::process::ExitCode;

use wb_core::json::arr;
use wb_core::{decode_source_bytes, SessionState, StepStatus};
use wb_registry::default_registry;

const USAGE: &str = "wb-cli: Eulenwerk-Programme prüfen, vervollständigen und ausführen

Aufruf:
  wb-cli providers
  wb-cli catalog <provider>
  wb-cli docs <provider>
  wb-cli complete <datei> <zeile> <spalte> [--provider eos1|eos2|eos3]
  wb-cli run <datei> [--provider eos1|eos2|eos3] [--max-steps N] [--json]
  wb-cli check-dir <ordner> [--provider eos1|eos2|eos3] [--max-steps N]

Standard: --provider eos3, --max-steps 50000";

struct Opts {
    provider: String,
    max_steps: usize,
    json: bool,
    rest: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts { provider: "eos3".into(), max_steps: 50_000, json: false, rest: Vec::new() };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--provider" => {
                i += 1;
                o.provider = args.get(i).ok_or("--provider braucht einen Wert")?.clone();
            }
            "--max-steps" => {
                i += 1;
                o.max_steps = args
                    .get(i)
                    .ok_or("--max-steps braucht einen Wert")?
                    .parse()
                    .map_err(|_| "--max-steps muss eine Zahl sein".to_string())?;
            }
            "--json" => o.json = true,
            a if a.starts_with("--") => return Err(format!("Unbekannte Option {}", a)),
            a => o.rest.push(a.to_string()),
        }
        i += 1;
    }
    Ok(o)
}

fn read_src(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    Ok(decode_source_bytes(&bytes))
}

fn run_file(path: &Path, provider: &str, max_steps: usize) -> Result<SessionState, String> {
    let reg = default_registry();
    let p = reg.get(provider).ok_or_else(|| format!("Unbekannter Provider '{}'", provider))?;
    let src = read_src(path)?;
    let mut s = p.create_session(&src);
    Ok(s.step(max_steps))
}

fn cmd_run(o: &Opts) -> Result<bool, String> {
    let file = o.rest.first().ok_or("Dateiname fehlt")?;
    let st = run_file(Path::new(file), &o.provider, o.max_steps)?;
    if o.json {
        println!("{}", st.to_json());
    } else {
        println!("Provider: {}", st.provider_id);
        println!("Status:   {}", st.status.as_str());
        println!("Schritte: {}", st.steps_executed);
        if let Some(l) = st.current_line {
            println!("Zeile:    {}", l);
        }
        for d in &st.diagnostics {
            println!("{} Zeile {}: {}", d.severity, d.line, d.message);
        }
        println!("Objekte:  {}", st.objects.len());
        println!("Szene:    {} Knoten", st.scene.nodes.len());
    }
    Ok(!matches!(st.status, StepStatus::Error(_)))
}

fn cmd_complete(o: &Opts) -> Result<bool, String> {
    let file = o.rest.first().ok_or("Dateiname fehlt")?;
    let line: usize = o.rest.get(1).ok_or("Zeile fehlt")?.parse().map_err(|_| "Ungültige Zeile".to_string())?;
    let col: usize = o.rest.get(2).ok_or("Spalte fehlt")?.parse().map_err(|_| "Ungültige Spalte".to_string())?;
    let reg = default_registry();
    let p = reg.get(&o.provider).ok_or_else(|| format!("Unbekannter Provider '{}'", o.provider))?;
    let src = read_src(Path::new(file))?;
    let items = p.complete(&src, line, col);
    println!("{}", arr(items.iter().map(|i| i.to_json())));
    Ok(true)
}

fn cmd_check_dir(o: &Opts) -> Result<bool, String> {
    let dir = o.rest.first().ok_or("Ordner fehlt")?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {}", dir, e))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x.eq_ignore_ascii_case("eos")).unwrap_or(false))
        .collect();
    files.sort();
    let (mut ok, mut warn, mut fail) = (0, 0, 0);
    for f in &files {
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match run_file(f, &o.provider, o.max_steps) {
            Ok(st) => {
                let warnings = st.diagnostics.iter().filter(|d| !d.is_error()).count();
                match &st.status {
                    StepStatus::Error(m) => {
                        fail += 1;
                        let line = st.diagnostics.iter().rev().find(|d| d.is_error()).map(|d| d.line).unwrap_or(0);
                        println!("FAIL  {:<28} Zeile {}: {}", name, line, m);
                    }
                    s => {
                        ok += 1;
                        if warnings > 0 {
                            warn += 1;
                        }
                        println!(
                            "OK    {:<28} {} nach {} Schritten, {} Warnung(en)",
                            name,
                            s.as_str(),
                            st.steps_executed,
                            warnings
                        );
                    }
                }
            }
            Err(e) => {
                fail += 1;
                println!("FAIL  {:<28} {}", name, e);
            }
        }
    }
    println!("--");
    println!("{} Dateien: {} ok ({} mit Warnungen), {} fehlgeschlagen", files.len(), ok, warn, fail);
    Ok(fail == 0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        println!("{}", USAGE);
        return ExitCode::from(2);
    };
    let o = match parse_opts(&args[1..]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let result = match cmd.as_str() {
        "providers" => {
            println!("{}", arr(default_registry().list().iter().map(|i| i.to_json())));
            Ok(true)
        }
        "catalog" => match o.rest.first().and_then(|id| default_registry().get(id).map(|p| p.catalog())) {
            Some(c) => {
                println!("{}", arr(c.iter().map(|x| x.to_json())));
                Ok(true)
            }
            None => Err("Provider fehlt oder ist unbekannt".to_string()),
        },
        "docs" => match o.rest.first().and_then(|id| default_registry().get(id).map(|p| p.docs())) {
            Some(d) => {
                println!("{}", d.to_json());
                Ok(true)
            }
            None => Err("Provider fehlt oder ist unbekannt".to_string()),
        },
        "complete" => cmd_complete(&o),
        "run" => cmd_run(&o),
        "check-dir" => cmd_check_dir(&o),
        "-h" | "--help" | "help" => {
            println!("{}", USAGE);
            Ok(true)
        }
        other => Err(format!("Unbekannter Befehl '{}'\n\n{}", other, USAGE)),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{}", e);
            ExitCode::from(2)
        }
    }
}
