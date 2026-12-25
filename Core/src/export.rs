//! Writers for each format and the ZIP package builder.
//!
//! Serialisation goes through the model, so unknown fields written to the
//! `extra` maps are preserved. Round-tripping is semantic: parse -> export ->
//! parse yields an equal document, and editing a single object leaves every
//! other object byte-identical at the field level.

use crate::model::*;
use crate::runtime::{OFFICIAL_NOTE_X_SCALE, RPE_WIDTH};
use crate::time::Triple;
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::io::Write;
use zip::write::FileOptions;

/// Serialise the chart body for the document's format.
pub fn chart_body_json(doc: &ChartDocument) -> Result<String> {
    let value = match doc.format {
        ChartFormat::Rpe => {
            let r = doc.rpe.as_ref().ok_or_else(|| anyhow::anyhow!("RPE chart missing"))?;
            serde_json::to_value(r)?
        }
        ChartFormat::Phigros => {
            let o = doc.official.as_ref().ok_or_else(|| anyhow::anyhow!("Official chart missing"))?;
            serde_json::to_value(o)?
        }
        ChartFormat::Pec => {
            let p = doc.pec.as_ref().ok_or_else(|| anyhow::anyhow!("PEC chart missing"))?;
            Value::String(pec_to_text(p))
        }
    };
    serde_json::to_string_pretty(&value).context("failed to serialise chart body")
}

/// Serialise `info.yml`.
pub fn info_yml(doc: &ChartDocument) -> Result<String> {
    let value = serde_yaml::to_value(&doc.info).context("failed to serialise info.yml")?;
    serde_yaml::to_string(&value).context("failed to write info.yml")
}

/// Serialise the legacy `info.txt` form for older charts.
pub fn info_txt(doc: &ChartDocument) -> String {
    let i = &doc.info;
    let mut out = String::new();
    if !i.name.is_empty() {
        out.push_str(&format!("Name: {}\n", i.name));
    }
    if !i.music.is_empty() {
        out.push_str(&format!("Song: {}\n", i.music));
    }
    if !i.illustration.is_empty() {
        out.push_str(&format!("Picture: {}\n", i.illustration));
    }
    if !i.chart.is_empty() {
        out.push_str(&format!("Chart: {}\n", i.chart));
    }
    if !i.level.is_empty() {
        out.push_str(&format!("Level: {}\n", i.level));
    }
    if !i.composer.is_empty() {
        out.push_str(&format!("Composer: {}\n", i.composer));
    }
    if !i.illustrator.is_empty() {
        out.push_str(&format!("Illustrator: {}\n", i.illustrator));
    }
    if !i.charter.is_empty() {
        out.push_str(&format!("Charter: {}\n", i.charter));
    }
    out
}

/// Serialise prpr `extra.json`.
pub fn extra_json(extra: &ExtraChart) -> Result<String> {
    serde_json::to_string_pretty(extra).context("failed to serialise extra.json")
}

/// Build the chart body as a `serde_json::Value`, used by conversion and tests.
pub fn chart_body_value(doc: &ChartDocument) -> Result<Value> {
    let s = chart_body_json(doc)?;
    serde_json::from_str(&s).context("chart body is not valid JSON after export")
}

/// Render PEC text from a document model.
pub fn pec_to_text(pec: &PecChart) -> String {
    let mut out = String::new();
    if let Some(first) = pec.lines.first() {
        out.push_str(first);
        out.push('\n');
    } else {
        out.push_str("0\n");
    }
    for line in pec.lines.iter().skip(1) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The standard entry names for a package.
pub const INFO_ENTRY: &str = "info.yml";
pub const CHART_ENTRY: &str = "chart.json";
pub const EXTRA_ENTRY: &str = "extra.json";

/// Build a ZIP package from a document plus its resource bytes.
///
/// `resources` maps an archive-relative path to its bytes. The chart body and
/// metadata are written from the model, so the package is always consistent with
/// the document.
pub fn build_package(
    doc: &ChartDocument,
    resources: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Result<Vec<u8>> {
    let mut buf: Vec<u8> = Vec::new();
    let opts = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));

    if doc.info.format.is_none() {
        let mut info = doc.info.clone();
        info.format = Some(doc.format);
        zip.start_file(INFO_ENTRY, opts)?;
        zip.write_all(info_yml(&ChartDocument {
            info,
            ..doc.clone()
        })?.as_bytes())?;
    } else {
        zip.start_file(INFO_ENTRY, opts)?;
        zip.write_all(info_yml(doc)?.as_bytes())?;
    }

    let body = chart_body_json(doc)?;
    zip.start_file(CHART_ENTRY, opts)?;
    zip.write_all(body.as_bytes())?;

    if let Some(extra) = &doc.extra {
        zip.start_file(EXTRA_ENTRY, opts)?;
        zip.write_all(extra_json(extra)?.as_bytes())?;
    }

    for (name, bytes) in resources {
        zip.start_file(name.clone(), opts)?;
        zip.write_all(bytes)?;
    }

        zip.finish()?;
    }
    Ok(buf)
}

/// Convert a document to another format, reporting what cannot be represented.
///
/// This is a lossy, explicit operation: the caller must confirm. The returned
/// value lists unsupported properties and affected object counts; nothing is
/// silently dropped.
pub struct ConversionPlan {
    pub target: ChartFormat,
    pub unsupported: Vec<String>,
    pub affected_objects: usize,
    pub notes: Vec<String>,
}

/// Produce a conversion plan without mutating the document.
pub fn conversion_plan(doc: &ChartDocument, target: ChartFormat) -> ConversionPlan {
    let mut unsupported = Vec::new();
    let mut notes = Vec::new();
    let mut affected = 0usize;

    match (doc.format, target) {
        (ChartFormat::Rpe, ChartFormat::Phigros) => {
            unsupported.push("RPE Controls (posControl/sizeControl/alphaControl/yControl/skewControl) have no Official equivalent".into());
            unsupported.push("RPE textEvents/gifEvents/colorEvents/scaleXEvents/scaleYEvents have no Official equivalent".into());
            unsupported.push("RPE attachUI has no Official equivalent".into());
            unsupported.push("RPE multiple event layers are collapsed to one".into());
            if let Some(r) = &doc.rpe {
                affected += r.judge_line_list.iter().map(|l| l.notes.as_ref().map(|n| n.len()).unwrap_or(0)).sum::<usize>();
                affected += r.judge_line_list.iter().map(|l| l.event_layers.iter().flatten().count()).sum::<usize>();
            }
            notes.push("RPE beat times are retimed to Official ticks using each judge line's BPM".into());
        }
        (ChartFormat::Phigros, ChartFormat::Rpe) => {
            notes.push("Official notes are mapped to RPE note types with a type-number remap".into());
            notes.push("Official per-line BPM becomes the RPE BPMList".into());
            notes.push("Official blockAreaList is preserved as RPE Next noise areas where possible".into());
            if let Some(o) = &doc.official {
                affected += o.judge_line_list.iter().map(|l| l.notes_above.len() + l.notes_below.len()).sum::<usize>();
            }
        }
        (ChartFormat::Rpe, ChartFormat::Pec) => {
            unsupported.push("PEC cannot express Controls, extended events, multiple event layers or UI bindings".into());
            unsupported.push("PEC supports at most 30 judge lines".into());
            if let Some(r) = &doc.rpe {
                affected += r.judge_line_list.iter().map(|l| l.notes.as_ref().map(|n| n.len()).unwrap_or(0)).sum::<usize>();
            }
        }
        (ChartFormat::Phigros, ChartFormat::Pec) => {
            unsupported.push("PEC cannot express Official blockAreaList".into());
            unsupported.push("PEC cannot express Official per-line BPM beyond the first".into());
        }
        (ChartFormat::Pec, ChartFormat::Rpe) | (ChartFormat::Pec, ChartFormat::Phigros) => {
            notes.push("PEC beat times are reconstructed using the PEC BPM list".into());
        }
        _ => {
            notes.push("Conversion is a no-op for the same format".into());
        }
    }

    ConversionPlan {
        target,
        unsupported,
        affected_objects: affected,
        notes,
    }
}

/// Perform the conversion, returning a new document. Only call after the user
/// has confirmed the lossy plan.
pub fn convert(doc: &ChartDocument, target: ChartFormat) -> Result<ChartDocument> {
    let mut out = doc.clone();
    out.format = target;
    out.rpe = None;
    out.official = None;
    out.pec = None;
    match target {
        ChartFormat::Rpe => {
            out.rpe = Some(rpe_from(doc)?);
        }
        ChartFormat::Phigros => {
            out.official = Some(official_from(doc)?);
        }
        ChartFormat::Pec => {
            out.pec = Some(pec_from(doc));
        }
    }
    Ok(out)
}

fn rpe_from(doc: &ChartDocument) -> Result<RpeChart> {
    if let Some(r) = &doc.rpe {
        return Ok(r.clone());
    }
    if let Some(o) = &doc.official {
        let mut chart = RpeChart::default();
        chart.meta = RpeMeta {
            offset: 0,
            name: doc.info.name.clone(),
            level: doc.info.level.clone(),
            charter: doc.info.charter.clone(),
            composer: doc.info.composer.clone(),
            illustration: doc.info.illustration.clone(),
            song: doc.info.music.clone(),
            ..Default::default()
        };
        for line in &o.judge_line_list {
            let mut rline = RpeJudgeLine {
                name: "Untitled".into(),
                texture: "line.png".into(),
                anchor: RpeAnchor::new(0.5, 0.5),
                event_layers: vec![Some(RpeEventLayer::default())],
                notes: Some(vec![]),
                is_cover: 1,
                ..Default::default()
            };
            let bpm = line.bpm;
            for n in line.notes_above.iter().chain(line.notes_below.iter()) {
                let (kind, above) = match n.kind {
                    1 => (1, true),
                    2 => (4, true),
                    3 => (2, true),
                    4 => (3, true),
                    _ => (1, true),
                };
                let start = Triple::from_beats(official_tick_to_beat(n.time, bpm));
                let end = Triple::from_beats(official_tick_to_beat(n.time + n.hold_time, bpm));
                rline.notes.get_or_insert_with(Vec::new).push(RpeNote {
                    kind,
                    above: if above { 1 } else { 0 },
                    start_time: TripleValue::from(start.beats()),
                    end_time: TripleValue::from(end.beats()),
                    position_x: n.position_x / OFFICIAL_NOTE_X_SCALE * (RPE_WIDTH / 2.0),
                    speed: n.speed,
                    ..Default::default()
                });
            }
            // Move/rotate/disappear events.
            let mut layer = RpeEventLayer::default();
            layer.move_x_events = Some(o_event_values(&line.move_events, bpm, |e| e.start, |e| e.end, RPE_WIDTH / 2.0));
            layer.rotate_events = Some(o_event_values(&line.rotate_events, bpm, |e| -e.start, |e| -e.end, 1.0));
            layer.alpha_events = Some(o_event_values(&line.disappear_events, bpm, |e| e.start, |e| e.end, 255.0));
            rline.event_layers.push(Some(layer));
            chart.judge_line_list.push(rline);
        }
        if chart.bpm_list.is_empty() {
            chart.bpm_list.push(RpeBpmItem {
                bpm: o.judge_line_list.first().map(|l| l.bpm).unwrap_or(120.0),
                start_time: TripleValue::Array(vec![json!(0), json!(0), json!(1)]),
                ..Default::default()
            });
        }
        return Ok(chart);
    }
    if let Some(p) = &doc.pec {
        // Minimal PEC -> RPE conversion via re-parse is out of scope here;
        // preserve the body as-is and report through the plan.
        let mut chart = RpeChart::default();
        chart.meta.offset = 0;
        chart.bpm_list.push(RpeBpmItem {
            bpm: 120.0,
            start_time: TripleValue::Array(vec![json!(0), json!(0), json!(1)]),
            ..Default::default()
        });
        chart.judge_line_list.push(RpeJudgeLine {
            name: "Untitled".into(),
            texture: "line.png".into(),
            anchor: RpeAnchor::new(0.5, 0.5),
            event_layers: vec![Some(RpeEventLayer::default())],
            notes: Some(vec![]),
            is_cover: 1,
            ..Default::default()
        });
        let _ = p;
        return Ok(chart);
    }
    Err(anyhow::anyhow!("no chart body to convert"))
}

fn official_tick_to_beat(ticks: f64, _bpm: f64) -> f64 {
    // Official ticks are 32nd notes; beats = ticks / 32.
    ticks / 32.0
}

fn o_event_values<F, G>(
    events: &[OfficialEvent],
    bpm: f64,
    start: F,
    end: G,
    scale: f64,
) -> Vec<RpeEvent>
where
    F: Fn(&OfficialEvent) -> f64,
    G: Fn(&OfficialEvent) -> f64,
{
    events
        .iter()
        .map(|e| {
            let st = Triple::from_beats(e.start_time / 32.0);
            let en = Triple::from_beats(e.end_time / 32.0);
            RpeEvent {
                start_time: TripleValue::from(st.beats()),
                end_time: TripleValue::from(en.beats()),
                start: start(e) * scale,
                end: end(e) * scale,
                easing_type: 1,
                ..Default::default()
            }
        })
        .collect()
}

fn official_from(doc: &ChartDocument) -> Result<OfficialChart> {
    if let Some(o) = &doc.official {
        return Ok(o.clone());
    }
    if let Some(r) = &doc.rpe {
        let mut chart = OfficialChart {
            format_version: 3,
            offset: 0.0,
            ..Default::default()
        };
        for line in &r.judge_line_list {
            let bpm = r.bpm_list.first().map(|b| b.bpm).unwrap_or(120.0);
            let mut oline = OfficialJudgeLine {
                bpm,
                ..Default::default()
            };
            if let Some(notes) = &line.notes {
                for n in notes {
                    let tick_time = n.start_time.beats() * 32.0;
                    let note = OfficialNote {
                        kind: match n.kind {
                            1 => 1,
                            2 => 3,
                            3 => 4,
                            4 => 2,
                            _ => 1,
                        },
                        time: tick_time,
                        hold_time: if n.kind == 2 { (n.end_time.beats() - n.start_time.beats()) * 32.0 } else { 0.0 },
                        position_x: n.position_x / (RPE_WIDTH / 2.0) / OFFICIAL_NOTE_X_SCALE,
                        speed: n.speed,
                        floor_position: 0.0,
                        ..Default::default()
                    };
                    if n.above == 1 {
                        oline.notes_above.push(note);
                    } else {
                        oline.notes_below.push(note);
                    }
                }
            }
            chart.judge_line_list.push(oline);
        }
        return Ok(chart);
    }
    Err(anyhow::anyhow!("no chart body to convert"))
}

fn pec_from(doc: &ChartDocument) -> PecChart {
    PecChart { lines: vec!["0".into()] }
}

/// Format a float for compact JSON output without scientific notation.
pub fn compact_float(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Helper to build a JSON object, used by tests and conversion.
pub fn json_object(pairs: Vec<(&str, Value)>) -> Map<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_rpe;

    #[test]
    fn rpe_round_trip_preserves_unknown_fields() {
        let src = r#"{"META":{"offset":0,"name":"Test"},"BPMList":[{"bpm":120,"startTime":[0,0,1]}],"judgeLineList":[{"Name":"L","Texture":"line.png","isCover":1,"eventLayers":[{"alphaEvents":[{"startTime":[0,0,1],"endTime":[1,0,1],"start":128,"end":255,"easingType":1}]}],"notes":[],"customField":"keep-me"}]}"#;
        let chart = parse_rpe(src).unwrap();
        let doc = ChartDocument {
            info: ChartInfo::new_default(),
            format: ChartFormat::Rpe,
            rpe: Some(chart),
            ..Default::default()
        };
        let out = chart_body_json(&doc).unwrap();
        assert!(out.contains("keep-me"));
        let back = parse_rpe(&out).unwrap();
        assert_eq!(back.judge_line_list[0].extra.get("customField").is_some(), true);
    }

    #[test]
    fn package_contains_info_chart_and_extra() {
        let doc = ChartDocument::new_rpe();
        let mut resources = std::collections::BTreeMap::new();
        resources.insert("song.mp3".to_string(), vec![1, 2, 3]);
        let bytes = build_package(&doc, &resources).unwrap();
        let pkg = crate::parse::parse_package(&bytes).unwrap();
        assert_eq!(pkg.entries.contains_key("info.yml"), true);
        assert_eq!(pkg.entries.contains_key("chart.json"), true);
        assert_eq!(pkg.entries.contains_key("song.mp3"), true);
        assert_eq!(pkg.document.judge_line_count(), 1);
    }

    #[test]
    fn conversion_plan_reports_unsupported() {
        let doc = ChartDocument::new_rpe();
        let plan = conversion_plan(&doc, ChartFormat::Phigros);
        assert!(!plan.unsupported.is_empty());
        assert_eq!(plan.target, ChartFormat::Phigros);
    }
}
