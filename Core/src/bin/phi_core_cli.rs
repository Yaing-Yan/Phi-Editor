//! Phi-Editor chart-core command line tool.
//!
//! Used by the app's tooling, the CI regression job and manual verification:
//!
//! ```text
//! phi-core-cli info     <package.pez|zip|json>
//! phi-core-cli parse    <package.pez|zip|json>
//! phi-core-cli check    <package.pez|zip|json>
//! phi-core-cli convert  <package.pez|zip|json> --to rpe|phigros|pec --out out.json
//! phi-core-cli export   <package.pez|zip|json> --out out.pez
//! ```

use phi_core::check::{check, Severity};
use phi_core::export::{build_package, chart_body_json, conversion_plan, convert};
use phi_core::model::ChartFormat;
use phi_core::parse::{parse_package, parse_rpe, parse_official};
use std::fs;
use std::path::Path;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
        exit(2);
    }
    let cmd = args[1].as_str();
    let file = args.get(2).map(|s| s.as_str()).unwrap_or("");
    let rc = match cmd {
        "info" => cmd_info(file),
        "parse" => cmd_parse(file),
        "check" => cmd_check(file),
        "convert" => cmd_convert(&args[3..]),
        "export" => cmd_export(&args[3..]),
        "version" => {
            println!("phi-core {}", phi_core::CORE_VERSION);
            0
        }
        _ => {
            usage();
            2
        }
    };
    exit(rc);
}

fn usage() {
    eprintln!("usage: phi-core-cli <info|parse|check|convert|export> <file> [options]");
}

fn read_input(path: &str) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    Ok(bytes)
}

/// Load a document from either a ZIP package or a bare JSON/PEC body.
fn load_document(path: &str) -> Result<phi_core::model::ChartDocument, String> {
    let bytes = read_input(path)?;
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".json") || lower.ends_with(".pec") {
        let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        if lower.ends_with(".json") {
            let format = phi_core::parse::detect_format(text, &None);
            let doc = match format {
                ChartFormat::Rpe => phi_core::model::ChartDocument {
                    rpe: Some(parse_rpe(text).map_err(|e| e.to_string())?),
                    format,
                    ..Default::default()
                },
                ChartFormat::Phigros => phi_core::model::ChartDocument {
                    official: Some(parse_official(text).map_err(|e| e.to_string())?),
                    format,
                    ..Default::default()
                },
                ChartFormat::Pec => phi_core::model::ChartDocument {
                    pec: Some(phi_core::model::PecChart { lines: text.lines().map(str::to_string).collect() }),
                    format,
                    ..Default::default()
                },
            };
            return Ok(doc);
        }
        let doc = phi_core::model::ChartDocument {
            pec: Some(phi_core::model::PecChart { lines: text.lines().map(str::to_string).collect() }),
            format: ChartFormat::Pec,
            ..Default::default()
        };
        return Ok(doc);
    }
    let pkg = parse_package(&bytes).map_err(|e| e.to_string())?;
    Ok(pkg.document)
}

fn cmd_info(path: &str) -> i32 {
    match load_document(path) {
        Ok(doc) => {
            println!("name:      {}", doc.info.name);
            println!("level:     {}", doc.info.level);
            println!("charter:   {}", doc.info.charter);
            println!("composer:  {}", doc.info.composer);
            println!("format:    {}", doc.format.as_str());
            println!("judgeLines: {}", doc.judge_line_count());
            println!("notes:     {}", doc.note_count());
            println!("bpmList:   {:?}", doc.bpm_list());
            0
        }
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

fn cmd_parse(path: &str) -> i32 {
    match load_document(path) {
        Ok(doc) => {
            println!("{}", chart_body_json(&doc).unwrap_or_default());
            0
        }
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

fn cmd_check(path: &str) -> i32 {
    match load_document(path) {
        Ok(doc) => {
            let findings = check(&doc);
            let mut errors = 0;
            let mut warnings = 0;
            let mut infos = 0;
            for f in &findings {
                match f.severity {
                    Severity::Error => errors += 1,
                    Severity::Warning => warnings += 1,
                    Severity::Info => infos += 1,
                }
                println!(
                    "[{}] {}: {} {}",
                    match f.severity {
                        Severity::Error => "ERROR",
                        Severity::Warning => "WARN",
                        Severity::Info => "INFO",
                    },
                    f.code,
                    f.message,
                    f.location.as_deref().unwrap_or("")
                );
            }
            println!("summary: {errors} error, {warnings} warning, {infos} info");
            if errors > 0 {
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

fn cmd_convert(args: &[String]) -> i32 {
    let file = args.first().map(|s| s.as_str()).unwrap_or("");
    let to = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let out = args.get(2).map(|s| s.as_str()).unwrap_or("");
    let Some(target) = ChartFormat::from_name(to) else {
        eprintln!("unknown target format: {to}");
        return 2;
    };
    let doc = match load_document(file) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let plan = conversion_plan(&doc, target);
    for u in &plan.unsupported {
        eprintln!("unsupported: {u}");
    }
    println!("affected objects: {}", plan.affected_objects);
    for n in &plan.notes {
        println!("note: {n}");
    }
    let converted = match convert(&doc, target) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    if out.is_empty() {
        println!("{}", chart_body_json(&converted).unwrap_or_default());
    } else {
        let text = chart_body_json(&converted).unwrap_or_default();
        if let Err(e) = fs::write(out, text) {
            eprintln!("cannot write {out}: {e}");
            return 1;
        }
        println!("wrote {out}");
    }
    0
}

fn cmd_export(args: &[String]) -> i32 {
    let file = args.first().map(|s| s.as_str()).unwrap_or("");
    let out = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let doc = match load_document(file) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let bytes = match build_package(&doc, &Default::default()) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    if let Some(parent) = Path::new(out).parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("cannot create {parent:?}: {e}");
                return 1;
            }
        }
    }
    if let Err(e) = fs::write(out, bytes) {
        eprintln!("cannot write {out}: {e}");
        return 1;
    }
    println!("wrote {out}");
    0
}
