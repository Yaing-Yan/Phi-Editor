//! C ABI used by the Swift app.
//!
//! One process-wide session holds the open document. All calls are
//! `phi_call(command, args_json)` and return a malloc'd JSON string that the
//! caller must release with [`phi_free`]. Every command answers with
//! `{"ok":true, ...}` or `{"ok":false,"error":"..."}` so the Swift side never
//! has to guess.
//!
//! The same functions back the command line tool, so the editor and the tests
//! exercise identical code paths.

use crate::check::check;
use crate::edit::apply_edit;
use crate::export::{build_package, chart_body_json, conversion_plan, convert, info_yml};
use crate::model::*;
use crate::parse::parse_package;
use crate::snapshot::snapshot;
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// Undo history budget: enough for large charts without unbounded growth.
const UNDO_BYTE_BUDGET: usize = 96 * 1024 * 1024;
const UNDO_MAX_DEPTH: usize = 200;

struct Session {
    doc: ChartDocument,
    path: Option<PathBuf>,
    /// Serialized documents, oldest first.
    undo: Vec<String>,
    redo: Vec<String>,
    undo_bytes: usize,
    dirty: bool,
}

impl Session {
    fn new(doc: ChartDocument) -> Self {
        Session {
            doc,
            path: None,
            undo: Vec::new(),
            redo: Vec::new(),
            undo_bytes: 0,
            dirty: false,
        }
    }

    fn snapshot_state(&self) -> Result<String> {
        Ok(serde_json::to_string(&PersistedDoc::from(&self.doc))?)
    }

    fn push_undo(&mut self) -> Result<()> {
        let state = self.snapshot_state()?;
        self.undo_bytes += state.len();
        self.undo.push(state);
        while self.undo.len() > UNDO_MAX_DEPTH || self.undo_bytes > UNDO_BYTE_BUDGET {
            if self.undo.is_empty() {
                break;
            }
            let removed = self.undo.remove(0);
            self.undo_bytes = self.undo_bytes.saturating_sub(removed.len());
        }
        self.redo.clear();
        self.dirty = true;
        Ok(())
    }

    fn restore(&mut self, state: String) -> Result<()> {
        let persisted: PersistedDoc = serde_json::from_str(&state).context("corrupt undo state")?;
        self.doc = persisted.into();
        Ok(())
    }
}

/// A document plus its format, for undo snapshots.
#[derive(serde::Serialize, serde::Deserialize)]
struct PersistedDoc {
    info: ChartInfo,
    format: ChartFormat,
    rpe: Option<RpeChart>,
    official: Option<OfficialChart>,
    pec: Option<PecChart>,
    extra: Option<ExtraChart>,
}

impl From<&ChartDocument> for PersistedDoc {
    fn from(d: &ChartDocument) -> Self {
        PersistedDoc {
            info: d.info.clone(),
            format: d.format,
            rpe: d.rpe.clone(),
            official: d.official.clone(),
            pec: d.pec.clone(),
            extra: d.extra.clone(),
        }
    }
}

impl From<PersistedDoc> for ChartDocument {
    fn from(p: PersistedDoc) -> Self {
        ChartDocument {
            info: p.info,
            format: p.format,
            rpe: p.rpe,
            official: p.official,
            pec: p.pec,
            extra: p.extra,
        }
    }
}

fn session() -> &'static Mutex<Option<Session>> {
    static SESSION: OnceLock<Mutex<Option<Session>>> = OnceLock::new();
    SESSION.get_or_init(|| Mutex::new(None))
}

fn with_session<T>(f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
    let mut guard = session().lock().map_err(|_| anyhow!("session lock poisoned"))?;
    let s = guard.as_mut().ok_or_else(|| anyhow!("no chart is open"))?;
    f(s)
}

/// Load a ZIP package or a bare chart body (JSON or PEC).
fn load_document(bytes: &[u8]) -> Result<(ChartDocument, Vec<String>)> {
    if bytes.starts_with(b"PK") {
        let pkg = parse_package(bytes)?;
        return Ok((pkg.document, pkg.diagnostics));
    }
    let text = std::str::from_utf8(bytes).context("chart file is not UTF-8 text")?;
    let format = crate::parse::detect_format(text, &None);
    let doc = match format {
        ChartFormat::Rpe => ChartDocument {
            rpe: Some(crate::parse::parse_rpe(text)?),
            format,
            ..Default::default()
        },
        ChartFormat::Phigros => ChartDocument {
            official: Some(crate::parse::parse_official(text)?),
            format,
            ..Default::default()
        },
        ChartFormat::Pec => {
            crate::pec::parse_pec(text)?;
            ChartDocument {
                pec: Some(PecChart { lines: text.lines().map(str::to_string).collect() }),
                format,
                ..Default::default()
            }
        }
    };
    Ok((doc, vec!["opened a bare chart file (no package metadata)".to_string()]))
}

/// Summary returned after opening or creating a chart.
fn summary(doc: &ChartDocument) -> Value {
    let bpm: Vec<(f64, f64)> = doc.bpm_list();
    json!({
        "format": doc.format.as_str(),
        "name": doc.info.name,
        "level": doc.info.level,
        "charter": doc.info.charter,
        "composer": doc.info.composer,
        "illustrator": doc.info.illustrator,
        "music": doc.info.music,
        "illustration": doc.info.illustration,
        "chart": doc.info.chart,
        "difficulty": doc.info.difficulty,
        "offset": doc.info.offset,
        "aspectRatio": doc.info.aspect_ratio,
        "backgroundDim": doc.info.background_dim,
        "lineLength": doc.info.line_length,
        "previewStart": doc.info.preview_start,
        "previewEnd": doc.info.preview_end,
        "tags": doc.info.tags,
        "intro": doc.info.intro,
        "unlockVideo": doc.info.unlock_video,
        "holdPartialCover": doc.info.hold_partial_cover,
        "judgeLines": doc.judge_line_count(),
        "notes": doc.note_count(),
        "bpm": bpm,
        "hasExtra": doc.extra.is_some(),
    })
}

fn handle(cmd: &str, args: &Value) -> Result<Value> {
    match cmd {
        "version" => Ok(json!({"ok": true, "version": crate::CORE_VERSION})),

        "new" => {
            let format = args
                .get("format")
                .and_then(|v| v.as_str())
                .and_then(ChartFormat::from_name)
                .unwrap_or(ChartFormat::Rpe);
            let doc = match format {
                ChartFormat::Rpe => ChartDocument::new_rpe(),
                ChartFormat::Phigros => ChartDocument::new_official(),
                ChartFormat::Pec => ChartDocument {
                    format: ChartFormat::Pec,
                    pec: Some(PecChart { lines: vec!["0".into(), "bp 0 120".into()] }),
                    ..Default::default()
                },
            };
            let s = summary(&doc);
            *session().lock().map_err(|_| anyhow!("lock"))? = Some(Session::new(doc));
            Ok(json!({"ok": true, "summary": s}))
        }

        "open" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing path"))?;
            let bytes = std::fs::read(path).with_context(|| format!("cannot read {path}"))?;
            let (doc, diagnostics) = load_document(&bytes).with_context(|| format!("cannot parse {path}"))?;
            let s = summary(&doc);
            let mut sess = Session::new(doc);
            sess.path = Some(PathBuf::from(path));
            *session().lock().map_err(|_| anyhow!("lock"))? = Some(sess);
            Ok(json!({"ok": true, "summary": s, "diagnostics": diagnostics}))
        }

        "close" => {
            *session().lock().map_err(|_| anyhow!("lock"))? = None;
            Ok(json!({"ok": true}))
        }

        "summary" => with_session(|s| Ok(json!({"ok": true, "summary": summary(&s.doc), "dirty": s.dirty}))),

        // Beat <-> seconds conversion using the document's BPM list. Used by
        // the Swift layer to verify its own tempo map against the core.
        "time" => with_session(|s| {
            let list = crate::time::BpmList::new(s.doc.bpm_list());
            let mut out_beats = Vec::new();
            for value in args.get("beats").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
                let beat = value.as_f64().unwrap_or(0.0);
                let seconds = list.beat_to_seconds(beat);
                out_beats.push(json!({"beat": beat, "seconds": seconds, "bpm": list.now_bpm(seconds)}));
            }
            let mut out_seconds = Vec::new();
            for value in args.get("seconds").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
                let seconds = value.as_f64().unwrap_or(0.0);
                out_seconds.push(json!({"seconds": seconds, "beat": list.seconds_to_beat(seconds)}));
            }
            Ok(json!({"ok": true, "beats": out_beats, "seconds": out_seconds}))
        }),

        "evaluate" => {
            let time = args.get("time").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let aspect = args.get("aspect").and_then(|v| v.as_f64()).unwrap_or(16.0 / 9.0).max(1e-3);
            let window = args
                .get("from")
                .and_then(|v| v.as_f64())
                .zip(args.get("to").and_then(|v| v.as_f64()));
            with_session(|s| {
                let snap = crate::snapshot::snapshot_windowed(&s.doc, time, aspect, window);
                Ok(json!({"ok": true, "snapshot": snap}))
            })
        }

        "edit" => {
            let op = args.get("op").cloned().unwrap_or(Value::Null);
            with_session(|s| {
                s.push_undo()?;
                apply_edit(&mut s.doc, &op)?;
                Ok(json!({"ok": true, "summary": summary(&s.doc), "dirty": true}))
            })
        }

        "edit_batch" => {
            let ops = args.get("ops").cloned().unwrap_or(Value::Null);
            with_session(|s| {
                s.push_undo()?;
                crate::edit::apply_batch(&mut s.doc, &ops)?;
                Ok(json!({"ok": true, "summary": summary(&s.doc), "dirty": true}))
            })
        }

        "undo" => with_session(|s| {
            let Some(state) = s.undo.pop() else { return Ok(json!({"ok": true, "undone": false})) };
            let current = s.snapshot_state()?;
            s.undo_bytes = s.undo_bytes.saturating_sub(state.len());
            s.redo.push(current);
            s.restore(state)?;
            s.dirty = true;
            Ok(json!({"ok": true, "undone": true, "summary": summary(&s.doc)}))
        }),

        "redo" => with_session(|s| {
            let Some(state) = s.redo.pop() else { return Ok(json!({"ok": true, "redone": false})) };
            let current = s.snapshot_state()?;
            s.undo.push(current);
            s.restore(state)?;
            s.dirty = true;
            Ok(json!({"ok": true, "redone": true, "summary": summary(&s.doc)}))
        }),

        "check" => with_session(|s| {
            let findings: Vec<Value> = check(&s.doc)
                .into_iter()
                .map(|f| {
                    json!({
                        "severity": match f.severity {
                            crate::check::Severity::Error => "error",
                            crate::check::Severity::Warning => "warning",
                            crate::check::Severity::Info => "info",
                        },
                        "code": f.code,
                        "message": f.message,
                        "location": f.location,
                    })
                })
                .collect();
            Ok(json!({"ok": true, "findings": findings}))
        }),

        "save" => {
            let path = args.get("path").and_then(|v| v.as_str()).map(str::to_string);
            with_session(|s| {
                let target = match path {
                    Some(p) => PathBuf::from(p),
                    None => s.path.clone().ok_or_else(|| anyhow!("no save path"))?,
                };
                let mut resources = std::collections::BTreeMap::new();
                // Preserve every non-chart, non-metadata entry of the original
                // package so audio, images, shaders and videos are not dropped.
                if let Some(existing) = &s.path {
                    if let Ok(bytes) = std::fs::read(existing) {
                        if let Ok(pkg) = parse_package(&bytes) {
                            for (name, data) in pkg.entries {
                                if name == "info.yml" || name == "chart.json" || name == "extra.json" {
                                    continue;
                                }
                                resources.insert(name, data);
                            }
                        }
                    }
                }
                let bytes = build_package(&s.doc, &resources)?;
                if let Some(parent) = target.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent).ok();
                    }
                }
                std::fs::write(&target, bytes).with_context(|| format!("cannot write {}", target.display()))?;
                s.path = Some(target.clone());
                s.dirty = false;
                Ok(json!({"ok": true, "path": target.to_string_lossy()}))
            })
        }

        "save_chart_json" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing path"))?;
            with_session(|s| {
                let body = chart_body_json(&s.doc)?;
                std::fs::write(path, body)?;
                Ok(json!({"ok": true}))
            })
        }

        "save_info_yml" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing path"))?;
            with_session(|s| {
                let text = info_yml(&s.doc)?;
                std::fs::write(path, text)?;
                Ok(json!({"ok": true}))
            })
        }

        "convert_plan" => {
            let target = args
                .get("target")
                .and_then(|v| v.as_str())
                .and_then(ChartFormat::from_name)
                .ok_or_else(|| anyhow!("missing or unknown target format"))?;
            with_session(|s| {
                let plan = conversion_plan(&s.doc, target);
                Ok(json!({
                    "ok": true,
                    "target": plan.target.as_str(),
                    "unsupported": plan.unsupported,
                    "affectedObjects": plan.affected_objects,
                    "notes": plan.notes,
                }))
            })
        }

        "convert" => {
            let target = args
                .get("target")
                .and_then(|v| v.as_str())
                .and_then(ChartFormat::from_name)
                .ok_or_else(|| anyhow!("missing or unknown target format"))?;
            with_session(|s| {
                s.push_undo()?;
                let converted = convert(&s.doc, target)?;
                s.doc = converted;
                Ok(json!({"ok": true, "summary": summary(&s.doc)}))
            })
        }

        "get_note" => {
            let line_index = args.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let note_index = args.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            with_session(|s| {
                let note = match s.doc.format {
                    ChartFormat::Rpe => {
                        let r = s.doc.rpe.as_ref().ok_or_else(|| anyhow!("no chart"))?;
                        let n = r
                            .judge_line_list
                            .get(line_index)
                            .and_then(|l| l.notes.as_ref())
                            .and_then(|n| n.get(note_index))
                            .ok_or_else(|| anyhow!("note out of range"))?;
                        json!({
                            "kind": n.kind,
                            "startBeat": n.start_time.beats(),
                            "endBeat": n.end_time.beats(),
                            "positionX": n.position_x,
                            "above": n.above == 1,
                            "fake": n.is_fake != 0,
                            "speed": n.speed,
                            "size": n.size,
                            "alpha": n.alpha,
                            "visibleTime": n.visible_time,
                            "yOffset": n.y_offset,
                            "judgeArea": n.judge_area,
                            "hitsound": n.hitsound,
                            "tint": n.color.or(n.tint).map(|c| json!([c.r, c.g, c.b])),
                        })
                    }
                    ChartFormat::Phigros => {
                        let o = s.doc.official.as_ref().ok_or_else(|| anyhow!("no chart"))?;
                        let line = o.judge_line_list.get(line_index).ok_or_else(|| anyhow!("line out of range"))?;
                        let (n, above) = if note_index < line.notes_above.len() {
                            (&line.notes_above[note_index], true)
                        } else {
                            (&line.notes_below[note_index.saturating_sub(line.notes_above.len())], false)
                        };
                        let r = crate::parse::official_seconds_per_tick(line.bpm);
                        json!({
                            "kind": n.kind,
                            "startBeat": n.time / 32.0,
                            "endBeat": (n.time + n.hold_time) / 32.0,
                            "positionX": n.position_x,
                            "above": above,
                            "fake": false,
                            "speed": n.speed,
                            "size": 1.0,
                            "alpha": 255,
                            "visibleTime": 999999.0,
                            "yOffset": 0.0,
                            "judgeArea": 1.0,
                            "hitsound": null,
                            "tint": null,
                            "time": n.time * r,
                        })
                    }
                    ChartFormat::Pec => return Err(anyhow!("PEC notes are edited as text")),
                };
                Ok(json!({"ok": true, "note": note}))
            })
        }

        "get_line" => {
            let index = args.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            with_session(|s| {
                let line = match s.doc.format {
                    ChartFormat::Rpe => {
                        let r = s.doc.rpe.as_ref().ok_or_else(|| anyhow!("no chart"))?;
                        let l = r.judge_line_list.get(index).ok_or_else(|| anyhow!("line out of range"))?;
                        json!({
                            "name": l.name,
                            "texture": l.texture,
                            "father": l.father,
                            "bpmfactor": l.bpmfactor,
                            "isCover": l.is_cover != 0,
                            "zOrder": l.z_order,
                            "anchorX": l.anchor.x,
                            "anchorY": l.anchor.y,
                            "rotateWithFather": l.rotate_with_father,
                            "attachUI": l.attach_ui,
                            "isGif": l.is_gif,
                            "eventLayers": l.event_layers.len(),
                        })
                    }
                    ChartFormat::Phigros => {
                        let o = s.doc.official.as_ref().ok_or_else(|| anyhow!("no chart"))?;
                        let l = o.judge_line_list.get(index).ok_or_else(|| anyhow!("line out of range"))?;
                        json!({
                            "name": format!("Line {}", index),
                            "texture": "line.png",
                            "father": null,
                            "bpmfactor": 1.0,
                            "isCover": true,
                            "zOrder": 0,
                            "anchorX": 0.5,
                            "anchorY": 0.5,
                            "rotateWithFather": null,
                            "attachUI": null,
                            "isGif": false,
                            "bpm": l.bpm,
                            "eventLayers": 1,
                        })
                    }
                    ChartFormat::Pec => return Err(anyhow!("PEC lines are edited as text")),
                };
                Ok(json!({"ok": true, "line": line}))
            })
        }

        "controls" => {
            let line_index = args.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            with_session(|s| {
                let chart = s.doc.rpe.as_ref().ok_or_else(|| anyhow!("not an RPE chart"))?;
                let line = chart.judge_line_list.get(line_index).ok_or_else(|| anyhow!("line out of range"))?;
                let dump = |list: &[RpeCtrlEvent], key: &str| -> Vec<Value> {
                    list.iter()
                        .map(|e| json!({"x": e.x, "value": e.value.get(key).copied().unwrap_or(1.0), "easing": e.easing}))
                        .collect()
                };
                Ok(json!({
                    "ok": true,
                    "alpha": dump(&line.alpha_control, "alpha"),
                    "size": dump(&line.size_control, "size"),
                    "pos": dump(&line.pos_control, "pos"),
                    "y": dump(&line.y_control, "y"),
                    "skew": dump(&line.skew_control, "skew"),
                }))
            })
        }

        "storyboard" => {
            let line_index = args.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            with_session(|s| {
                let chart = s.doc.rpe.as_ref().ok_or_else(|| anyhow!("not an RPE chart"))?;
                let line = chart.judge_line_list.get(line_index).ok_or_else(|| anyhow!("line out of range"))?;
                let ext = line.extended.clone().unwrap_or_default();
                let num = |es: &Option<Vec<RpeEvent>>| -> Vec<Value> {
                    es.as_ref()
                        .map(|es| {
                            es.iter()
                                .map(|e| json!({
                                    "startBeat": e.start_time.beats(), "endBeat": e.end_time.beats(),
                                    "start": e.start, "end": e.end, "easingType": e.easing_type,
                                }))
                                .collect()
                        })
                        .unwrap_or_default()
                };
                let texts: Vec<Value> = ext
                    .text_events
                    .as_ref()
                    .map(|es| {
                        es.iter()
                            .map(|e| json!({
                                "startBeat": e.start_time.beats(), "endBeat": e.end_time.beats(),
                                "start": e.start, "end": e.end, "font": e.font, "easingType": e.easing_type,
                            }))
                            .collect()
                    })
                    .unwrap_or_default();
                let colors: Vec<Value> = ext
                    .color_events
                    .as_ref()
                    .map(|es| {
                        es.iter()
                            .map(|e| json!({
                                "startBeat": e.start_time.beats(), "endBeat": e.end_time.beats(),
                                "start": e.start, "end": e.end, "easingType": e.easing_type,
                            }))
                            .collect()
                    })
                    .unwrap_or_default();
                Ok(json!({
                    "ok": true,
                    "text": texts,
                    "color": colors,
                    "scaleX": num(&ext.scale_x_events),
                    "scaleY": num(&ext.scale_y_events),
                    "gif": num(&ext.gif_events),
                    "incline": num(&ext.incline_events),
                    "paint": num(&ext.paint_events),
                }))
            })
        }

        "extra" => with_session(|s| {
            let effects: Vec<Value> = s
                .doc
                .extra
                .as_ref()
                .map(|e| e.effects.iter().map(|x| json!({"shader": x.shader, "global": x.global, "vars": x.vars.keys().collect::<Vec<_>>()})).collect())
                .unwrap_or_default();
            let videos: Vec<Value> = s
                .doc
                .extra
                .as_ref()
                .map(|e| e.videos.iter().map(|v| json!({"path": v.path, "scale": v.scale})).collect())
                .unwrap_or_default();
            Ok(json!({"ok": true, "effects": effects, "videos": videos}))
        }),

        "timeline" => with_session(|s| {
            // Compact data for the timeline: notes and events only, no textures.
            let mut notes: Vec<Value> = Vec::new();
            let mut events: Vec<Value> = Vec::new();
            let mut blocks: Vec<Value> = Vec::new();
            match s.doc.format {
                ChartFormat::Rpe => {
                    if let Some(r) = &s.doc.rpe {
                        let bpm = crate::parse::rpe_bpm_list(r);
                        for (li, line) in r.judge_line_list.iter().enumerate() {
                            if let Some(ns) = &line.notes {
                                for (ni, n) in ns.iter().enumerate() {
                                    notes.push(json!({
                                        "line": li, "index": ni, "kind": n.kind,
                                        "time": bpm.time_beats(n.start_time.beats()),
                                        "endTime": bpm.time_beats(n.end_time.beats()),
                                        "beat": n.start_time.beats(),
                                        "endBeat": n.end_time.beats(),
                                        "x": n.position_x / (crate::runtime::RPE_WIDTH / 2.0),
                                        "above": n.above == 1, "fake": n.is_fake != 0,
                                    }));
                                }
                            }
                            for (layer_index, layer) in line.event_layers.iter().enumerate() {
                                if let Some(layer) = layer {
                                    for (kind, events_opt) in [
                                        ("alpha", &layer.alpha_events),
                                        ("moveX", &layer.move_x_events),
                                        ("moveY", &layer.move_y_events),
                                        ("rotate", &layer.rotate_events),
                                    ] {
                                        if let Some(es) = events_opt {
                                            for (ei, e) in es.iter().enumerate() {
                                                events.push(json!({
                                                    "line": li, "layer": layer_index, "kind": kind, "index": ei,
                                                    "startBeat": e.start_time.beats(), "endBeat": e.end_time.beats(),
                                                    "start": e.start, "end": e.end, "easingType": e.easing_type,
                                                }));
                                            }
                                        }
                                    }
                                    if let Some(es) = &layer.speed_events {
                                        for (ei, e) in es.iter().enumerate() {
                                            events.push(json!({
                                                "line": li, "layer": layer_index, "kind": "speed", "index": ei,
                                                "startBeat": e.start_time.beats(), "endBeat": e.end_time.beats(),
                                                "start": e.start, "end": e.end, "easingType": 1,
                                            }));
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(bs) = &r.block_area_list {
                            for (bi, b) in bs.iter().enumerate() {
                                blocks.push(json!({
                                    "index": bi,
                                    "appear": bpm.time_beats(b.appear_time.beats()),
                                    "disappear": bpm.time_beats(b.disappear_time.beats()),
                                    "subtract": b.is_invert,
                                }));
                            }
                        }
                    }
                }
                ChartFormat::Phigros => {
                    if let Some(o) = &s.doc.official {
                        for (li, line) in o.judge_line_list.iter().enumerate() {
                            let r = crate::parse::official_seconds_per_tick(line.bpm);
                            for (above, ns) in [(true, &line.notes_above), (false, &line.notes_below)] {
                                for (ni, n) in ns.iter().enumerate() {
                                    notes.push(json!({
                                        "line": li, "index": ni, "kind": n.kind,
                                        "time": n.time * r, "endTime": (n.time + n.hold_time) * r,
                                        "beat": n.time / 32.0, "endBeat": (n.time + n.hold_time) / 32.0,
                                        "x": n.position_x * crate::runtime::OFFICIAL_NOTE_X_SCALE,
                                        "above": above, "fake": false,
                                    }));
                                }
                            }
                        }
                        for (bi, b) in o.block_area_list.iter().enumerate() {
                            blocks.push(json!({
                                "index": bi, "appear": b.appear_time, "disappear": b.disappear_time,
                                "subtract": b.is_subtract,
                            }));
                        }
                    }
                }
                ChartFormat::Pec => {
                    // PEC is text, but the timeline still needs notes/events.
                    if let Some(p) = &s.doc.pec {
                        if let Ok(pec) = crate::pec::parse_pec(&p.lines.join("\n")) {
                            for (li, line) in pec.lines.iter().enumerate() {
                                for (ni, n) in line.notes.iter().enumerate() {
                                    notes.push(json!({
                                        "line": li, "index": ni, "kind": n.kind,
                                        "time": n.start_beat, "endTime": n.end_beat,
                                        "beat": n.start_beat, "endBeat": n.end_beat,
                                        "x": n.x_raw / 1024.0,
                                        "above": n.above, "fake": n.fake,
                                    }));
                                }
                                for (kind, list) in [
                                    ("moveX", &line.move_x),
                                    ("moveY", &line.move_y),
                                    ("rotate", &line.rotate),
                                    ("alpha", &line.alpha),
                                ] {
                                    for (ei, e) in list.iter().enumerate() {
                                        events.push(json!({
                                            "line": li, "layer": 0, "kind": kind, "index": ei,
                                            "startBeat": e.start_time, "endBeat": e.end_time,
                                            "start": e.end, "end": e.end, "easingType": e.easing,
                                        }));
                                    }
                                }
                                for (ei, (beat, value)) in line.speed.iter().enumerate() {
                                    events.push(json!({
                                        "line": li, "layer": 0, "kind": "speed", "index": ei,
                                        "startBeat": beat, "endBeat": beat,
                                        "start": value, "end": value, "easingType": 1,
                                    }));
                                }
                            }
                        }
                    }
                }
            }
            Ok(json!({"ok": true, "notes": notes, "events": events, "blocks": blocks}))
        }),

        "entries" => with_session(|s| {
            let mut names = Vec::new();
            if let Some(p) = &s.path {
                if let Ok(bytes) = std::fs::read(p) {
                    if let Ok(pkg) = parse_package(&bytes) {
                        names = pkg.entries.keys().cloned().collect();
                    }
                }
            }
            Ok(json!({"ok": true, "entries": names}))
        }),

        "read_entry" => {
            let name = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing name"))?;
            with_session(|s| {
                let p = s.path.clone().ok_or_else(|| anyhow!("no package open"))?;
                let bytes = std::fs::read(&p)?;
                let pkg = parse_package(&bytes)?;
                let data = pkg.entries.get(name).ok_or_else(|| anyhow!("entry {name} not found"))?;
                use base64::Engine;
                Ok(json!({"ok": true, "base64": base64::engine::general_purpose::STANDARD.encode(data)}))
            })
        }

        other => Err(anyhow!("unknown command '{other}'")),
    }
}

/// Run one command. `cmd` is a NUL-terminated UTF-8 string, `args` is a
/// NUL-terminated JSON object (may be NULL for `{}`).
///
/// # Safety
/// Both pointers must be valid NUL-terminated C strings or NULL.
#[no_mangle]
pub unsafe extern "C" fn phi_call(cmd: *const c_char, args: *const c_char) -> *mut c_char {
    let cmd = if cmd.is_null() { String::new() } else { CStr::from_ptr(cmd).to_string_lossy().into_owned() };
    let args_value: Value = if args.is_null() {
        json!({})
    } else {
        let text = CStr::from_ptr(args).to_string_lossy().into_owned();
        serde_json::from_str(&text).unwrap_or_else(|e| json!({"__parse_error": e.to_string()}))
    };
    let response = match handle(&cmd, &args_value) {
        Ok(v) => v,
        Err(e) => json!({"ok": false, "error": format!("{e:#}")}),
    };
    let text = serde_json::to_string(&response).unwrap_or_else(|_| "{\"ok\":false,\"error\":\"encode\"}".to_string());
    match CString::new(text) {
        Ok(c) => c.into_raw(),
        Err(_) => CString::new("{\"ok\":false,\"error\":\"nul\"}").unwrap().into_raw(),
    }
}

/// Free a string returned by [`phi_call`].
///
/// # Safety
/// `ptr` must come from `phi_call` and must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn phi_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

/// Static version string (do not free).
#[no_mangle]
pub extern "C" fn phi_version() -> *const c_char {
    static VERSION: OnceLock<CString> = OnceLock::new();
    VERSION
        .get_or_init(|| CString::new(crate::CORE_VERSION).unwrap_or_else(|_| CString::new("0").unwrap()))
        .as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    /// The session is process-wide, so ABI tests must not interleave.
    fn test_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    fn call(cmd: &str, args: Value) -> Value {
        let c = CString::new(cmd).unwrap();
        let a = CString::new(args.to_string()).unwrap();
        unsafe {
            let ptr = phi_call(c.as_ptr(), a.as_ptr());
            let text = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            phi_free(ptr);
            serde_json::from_str(&text).unwrap()
        }
    }

    #[test]
    fn new_edit_undo_redo_through_the_abi() {
        let _guard = test_lock();
        let v = call("new", json!({"format":"rpe"}));
        assert_eq!(v["ok"], true);
        assert_eq!(v["summary"]["format"], "rpe");

        let v = call("edit", json!({"op":{"cmd":"add_note","line":0,"kind":"tap","beat":4.0,"x":10.0}}));
        assert_eq!(v["ok"], true);
        assert_eq!(v["summary"]["notes"], 1);

        let v = call("evaluate", json!({"time":0.0,"aspect":1.777}));
        assert_eq!(v["ok"], true);
        assert_eq!(v["snapshot"]["notes"].as_array().unwrap().len(), 1);

        let v = call("undo", json!({}));
        assert_eq!(v["undone"], true);
        assert_eq!(v["summary"]["notes"], 0);

        let v = call("redo", json!({}));
        assert_eq!(v["redone"], true);
        assert_eq!(v["summary"]["notes"], 1);
    }

    #[test]
    fn errors_are_reported_not_panicked() {
        let _guard = test_lock();
        let v = call("nonsense", json!({}));
        assert_eq!(v["ok"], false);
        assert!(v["error"].as_str().unwrap().contains("unknown command"));

        let v = call("edit", json!({"op":{"cmd":"set_note","line":99,"index":0,"field":"positionX","value":1}}));
        assert_eq!(v["ok"], false);
    }

    #[test]
    fn edit_batch_is_one_undo_step() {
        let _guard = test_lock();
        call("new", json!({"format":"rpe"}));
        let v = call(
            "edit_batch",
            json!({"ops":[
                {"cmd":"add_note","line":0,"kind":"hold","beat":1.0,"endBeat":3.0,"x":0.0},
                {"cmd":"set_note","line":0,"index":0,"field":"positionX","value":42.0}
            ]}),
        );
        assert_eq!(v["ok"], true, "{v}");
        assert_eq!(v["summary"]["notes"], 1);
        let v = call("undo", json!({}));
        assert_eq!(v["undone"], true);
        assert_eq!(v["summary"]["notes"], 0, "one batch must be one undo step");
    }

    #[test]
    fn pec_timeline_exposes_notes() {
        let _guard = test_lock();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pec.pec");
        std::fs::write(&path, "150\nbp 0 120\nn1 0 4 512 1 0\ncp 0 0 1024 700\n").unwrap();
        let v = call("open", json!({"path": path.to_string_lossy()}));
        assert_eq!(v["ok"], true, "{v}");
        let v = call("timeline", json!({}));
        assert_eq!(v["ok"], true, "{v}");
        assert_eq!(v["notes"].as_array().unwrap().len(), 1);
        assert_eq!(v["events"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn save_and_reopen_preserves_content() {
        let _guard = test_lock();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.pez");
        call("new", json!({"format":"rpe"}));
        call("edit", json!({"op":{"cmd":"add_note","line":0,"kind":"tap","beat":1.0,"x":5.0}}));
        let v = call("save", json!({"path": path.to_string_lossy()}));
        assert_eq!(v["ok"], true, "{v}");
        let v = call("open", json!({"path": path.to_string_lossy()}));
        assert_eq!(v["ok"], true, "{v}");
        assert_eq!(v["summary"]["notes"], 1);
    }
}
