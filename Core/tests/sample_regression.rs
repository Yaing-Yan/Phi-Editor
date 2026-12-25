//! Real-sample regression.
//!
//! Scans the workspace sample directory (set by `PHI_SAMPLES_DIR`) for every
//! `.pez`/`.zip` chart and performs:
//!
//! ```text
//! Import -> Parse -> Serialize -> Reimport -> Compare
//! Import -> Modify one object -> Serialize -> Reimport -> Compare (others unchanged)
//! ```
//!
//! The test is skipped when `PHI_SAMPLES_DIR` is unset, so the GitHub Actions
//! build — which does not ship the copyrighted samples — still runs green. Run
//! locally with:
//! `PHI_SAMPLES_DIR=/path/to/samples cargo test --test sample_regression -- --nocapture`

use phi_core::check::{check, Severity};
use phi_core::export::{build_package, chart_body_json};
use phi_core::model::*;
use phi_core::parse::parse_package;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn samples_dir() -> Option<PathBuf> {
    std::env::var_os("PHI_SAMPLES_DIR").map(PathBuf::from)
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // Sample roots are `resource/` and `output/`; skip reference checkouts,
    // build caches and tooling directories that also contain unrelated ZIPs.
    const SKIP: &[&str] = &[
        "Phi-TKC", "Phi-TKC-render-lib", "ReChigros", "work", "Phi-Editor", "target",
        ".ios-verify", ".git", "node_modules", "third_party", "build",
    ];
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if SKIP.contains(&name) {
                    continue;
                }
            }
            collect_files(&p, out);
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            if ext.eq_ignore_ascii_case("pez") {
                out.push(p);
            } else if ext.eq_ignore_ascii_case("zip")
                && p.components().any(|c| c.as_os_str() == "output")
            {
                out.push(p);
            }
        }
    }
}

/// Canonicalise JSON so `0` and `0.0` compare equal: numbers become f64.
fn canon(v: &Value) -> Value {
    match v {
        Value::Number(n) => Value::from(n.as_f64().unwrap_or(f64::NAN)),
        Value::Array(a) => Value::Array(a.iter().map(canon).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), canon(v))).collect()),
        other => other.clone(),
    }
}

fn body_value(doc: &ChartDocument) -> Value {
    serde_json::from_str(&chart_body_json(doc).unwrap()).unwrap()
}

#[test]
fn real_samples_parse_and_round_trip() {
    let Some(dir) = samples_dir() else {
        eprintln!("sample regression skipped: set PHI_SAMPLES_DIR to a directory of .pez files");
        return;
    };
    let mut files = Vec::new();
    collect_files(&dir, &mut files);
    files.sort();

    let mut parsed = 0usize;
    let mut with_block_areas = 0usize;
    let mut with_extra = 0usize;
    let mut with_unknown_fields = 0usize;
    let mut total_findings = 0usize;
    let mut errors = 0usize;

    for path in &files {
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let pkg = parse_package(&bytes).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
        let doc = pkg.document;
        parsed += 1;

        if doc.official.as_ref().map_or(false, |o| !o.block_area_list.is_empty()) {
            with_block_areas += 1;
        }
        if doc.extra.is_some() {
            with_extra += 1;
        }
        if count_unknown(&doc) > 0 {
            with_unknown_fields += 1;
        }

        let findings = check(&doc);
        total_findings += findings.len();
        let errs: Vec<_> = findings.iter().filter(|f| f.severity == Severity::Error).collect();
        errors += errs.len();
        for f in errs.iter().take(5) {
            eprintln!("ERROR {} in {}: {} {} {}", f.code, path.display(), f.message, f.location.as_deref().unwrap_or(""), "");
        }

        // --- Round trip: serialize the body, reparse, compare canonical JSON.
        let body = chart_body_json(&doc).unwrap();
        let back = match doc.format {
            ChartFormat::Rpe => ChartDocument {
                rpe: Some(phi_core::parse::parse_rpe(&body).unwrap_or_else(|e| panic!("reparse RPE {}: {e}", path.display()))),
                format: doc.format,
                ..Default::default()
            },
            ChartFormat::Phigros => ChartDocument {
                official: Some(phi_core::parse::parse_official(&body).unwrap_or_else(|e| panic!("reparse Official {}: {e}", path.display()))),
                format: doc.format,
                ..Default::default()
            },
            ChartFormat::Pec => ChartDocument {
                pec: Some(PecChart { lines: body.lines().map(str::to_string).collect() }),
                format: doc.format,
                ..Default::default()
            },
        };
        assert_eq!(
            canon(&body_value(&doc)),
            canon(&body_value(&back)),
            "round-trip mismatch for {}",
            path.display()
        );

        // --- Edit one object and ensure only it changed.
        if let Some(edited) = edit_one_note(&doc) {
            let before = canon(&body_value(&doc));
            let after = canon(&body_value(&edited));
            assert_ne!(before, after, "edit did not change anything for {}", path.display());
            assert_only_target_changed(&doc, &edited, path);
        }
    }

    println!(
        "sample regression: {} files parsed, {} with blockAreaList, {} with extra.json, {} with unknown fields, {} findings ({} errors)",
        parsed, with_block_areas, with_extra, with_unknown_fields, total_findings, errors
    );
    assert!(parsed > 0, "no sample files found under {}", dir.display());
    assert_eq!(errors, 0, "real samples must not produce error-severity findings");
}

/// Count unknown keys captured in `extra` maps across the document.
fn count_unknown(doc: &ChartDocument) -> usize {
    let mut n = doc.info.extra.len();
    match doc.format {
        ChartFormat::Rpe => {
            if let Some(r) = &doc.rpe {
                n += r.extra.len() + r.meta.extra.len();
                for l in &r.judge_line_list {
                    n += l.extra.len();
                    for layer in l.event_layers.iter().flatten() {
                        n += layer.extra.len();
                        for evs in [
                            layer.alpha_events.as_ref(),
                            layer.move_x_events.as_ref(),
                            layer.move_y_events.as_ref(),
                            layer.rotate_events.as_ref(),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            n += evs.iter().map(|e| e.extra.len()).sum::<usize>();
                        }
                        for e in layer.speed_events.iter().flatten() {
                            n += e.extra.len();
                        }
                    }
                    for nt in l.notes.iter().flatten() {
                        n += nt.extra.len();
                    }
                }
            }
        }
        ChartFormat::Phigros => {
            if let Some(o) = &doc.official {
                n += o.extra.len();
                for l in &o.judge_line_list {
                    n += l.extra.len();
                    n += l.speed_events.iter().map(|e| e.extra.len()).sum::<usize>();
                    n += l
                        .move_events
                        .iter()
                        .chain(l.rotate_events.iter())
                        .chain(l.disappear_events.iter())
                        .map(|e| e.extra.len())
                        .sum::<usize>();
                    n += l
                        .notes_above
                        .iter()
                        .chain(l.notes_below.iter())
                        .map(|e| e.extra.len())
                        .sum::<usize>();
                }
                n += o.block_area_list.iter().map(|b| b.extra.len()).sum::<usize>();
            }
        }
        ChartFormat::Pec => {}
    }
    n
}

/// Modify exactly one note; `None` when the chart has no notes or format is PEC.
fn edit_one_note(doc: &ChartDocument) -> Option<ChartDocument> {
    match doc.format {
        ChartFormat::Rpe => {
            let r = doc.rpe.as_ref()?;
            let li = r
                .judge_line_list
                .iter()
                .position(|l| l.notes.as_ref().map_or(false, |n| !n.is_empty()))?;
            let mut edited = doc.clone();
            let notes = edited.rpe.as_mut()?.judge_line_list[li].notes.as_mut()?;
            notes[0].position_x += 123.0;
            Some(edited)
        }
        ChartFormat::Phigros => {
            let o = doc.official.as_ref()?;
            let li = o
                .judge_line_list
                .iter()
                .position(|l| !l.notes_above.is_empty() || !l.notes_below.is_empty())?;
            let mut edited = doc.clone();
            let line = &mut edited.official.as_mut()?.judge_line_list[li];
            if !line.notes_above.is_empty() {
                line.notes_above[0].position_x += 123.0;
            } else {
                line.notes_below[0].position_x += 123.0;
            }
            Some(edited)
        }
        ChartFormat::Pec => None,
    }
}

/// Assert that only the edited note's X position differs.
fn assert_only_target_changed(orig: &ChartDocument, edited: &ChartDocument, path: &Path) {
    let mut a = body_value(orig);
    let mut b = body_value(edited);
    // Normalise numbers so the comparison is numeric, then neutralise the one
    // field we intentionally changed.
    a = canon(&a);
    b = canon(&b);
    match orig.format {
        ChartFormat::Rpe => {
            let la = locate_first_note(&a, true).expect("RPE note to edit");
            let lb = locate_first_note(&b, true).expect("RPE note to edit");
            // Paths must be identical and only `positionX` may differ.
            let pa = format!("{la}.positionX");
            let pb = format!("{lb}.positionX");
            assert_eq!(la, lb);
            set_by_path(&mut a, &pa, Value::Null);
            set_by_path(&mut b, &pb, Value::Null);
            assert_eq!(a, b, "edit changed unrelated content in {}", path.display());
        }
        ChartFormat::Phigros => {
            let la = locate_first_note(&a, false).expect("Official note to edit");
            let lb = locate_first_note(&b, false).expect("Official note to edit");
            let pa = format!("{la}.positionX");
            let pb = format!("{lb}.positionX");
            assert_eq!(la, lb);
            set_by_path(&mut a, &pa, Value::Null);
            set_by_path(&mut b, &pb, Value::Null);
            assert_eq!(a, b, "edit changed unrelated content in {}", path.display());
        }
        ChartFormat::Pec => {}
    }
}

/// Return a dotted/indexed JSON path (`.judgeLineList[3].notes[0]`) to the first
/// note with a non-empty array in either format.
fn locate_first_note(v: &Value, rpe: bool) -> Option<String> {
    let lines = v.get("judgeLineList")?.as_array()?;
    for (li, line) in lines.iter().enumerate() {
        let key = if rpe { "notes" } else { "notesAbove" };
        if line.get(key).and_then(|n| n.as_array()).map_or(false, |n| !n.is_empty()) {
            return Some(format!("judgeLineList[{li}].{key}[0]"));
        }
        if !rpe {
            if line.get("notesBelow").and_then(|n| n.as_array()).map_or(false, |n| !n.is_empty()) {
                return Some(format!("judgeLineList[{li}].notesBelow[0]"));
            }
        }
    }
    None
}

/// Set a dotted/indexed path to a value (supports `a[0].b`).
fn set_by_path(v: &mut Value, path: &str, value: Value) {
    let mut cur = v;
    for part in path.split('.') {
        if let Some(rest) = part.strip_prefix('[') {
            let idx: usize = rest.trim_end_matches(']').parse().unwrap();
            cur = &mut cur[idx];
        } else if let Some(name) = part.strip_suffix(']') {
            if let Some((key, idx)) = name.split_once('[') {
                let idx: usize = idx.parse().unwrap();
                cur = &mut cur[key][idx];
            }
        } else {
            cur = &mut cur[part];
        }
    }
    *cur = value;
}

#[test]
fn package_builders_are_zip() {
    let doc = ChartDocument::new_rpe();
    let bytes = build_package(&doc, &Default::default()).unwrap();
    assert_eq!(&bytes[..2], b"PK");
    let pkg = parse_package(&bytes).unwrap();
    assert_eq!(pkg.document.format, ChartFormat::Rpe);
    assert!(pkg.entries.contains_key("info.yml"));
}
