//! Document edit operations.
//!
//! Edits are expressed as small JSON commands so the Swift UI and the command
//! line tool share one implementation. Every operation returns a typed error
//! instead of silently ignoring an unknown field: the editor must never drop
//! data it does not understand.
//!
//! Field names follow the on-disk camelCase spelling so a command is readable
//! next to the JSON it edits.

use crate::model::*;
use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;
use std::collections::BTreeMap;

/// Apply several commands as one undo transaction (the caller pushes a single
/// undo snapshot around this).
pub fn apply_batch(doc: &mut ChartDocument, ops: &Value) -> Result<()> {
    let list = ops.as_array().ok_or_else(|| anyhow!("ops must be an array"))?;
    for op in list {
        apply_edit(doc, op)?;
    }
    Ok(())
}

/// Apply one edit command to a document.
pub fn apply_edit(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let cmd = op.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
    match cmd {
        "set_info" => set_info(doc, op),
        "set_line" => set_line(doc, op),
        "add_line" => add_line(doc, op),
        "delete_line" => delete_line(doc, op),
        "set_note" => set_note(doc, op),
        "add_note" => add_note(doc, op),
        "delete_note" => delete_note(doc, op),
        "set_event" => set_event(doc, op),
        "add_event" => add_event(doc, op),
        "delete_event" => delete_event(doc, op),
        "set_block" => set_block(doc, op),
        "add_block" => add_block(doc, op),
        "delete_block" => delete_block(doc, op),
        "set_bpm" => set_bpm(doc, op),
        "add_bpm" => add_bpm(doc, op),
        "set_extra" => set_extra(doc, op),
        "add_effect" => add_effect(doc, op),
        "delete_effect" => delete_effect(doc, op),
        "add_video" => add_video(doc, op),
        "delete_video" => delete_video(doc, op),
        "set_raw" => set_raw(doc, op),
        "batch" => batch(doc, op),
        "add_control" => add_control(doc, op),
        "set_control" => set_control(doc, op),
        "delete_control" => delete_control(doc, op),
        "add_ext_event" => add_ext_event(doc, op),
        "delete_ext_event" => delete_ext_event(doc, op),
        "set_ext_event" => set_ext_event(doc, op),
        other => bail!("unknown edit command '{other}'"),
    }
}

fn get_str<'a>(op: &'a Value, key: &str) -> Result<&'a str> {
    op.get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("missing string field '{key}'"))
}

fn get_usize(op: &Value, key: &str) -> Result<usize> {
    op.get(key)
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .ok_or_else(|| anyhow!("missing index field '{key}'"))
}

fn get_f64(op: &Value, key: &str) -> Result<f64> {
    op.get(key)
        .and_then(|v| v.as_f64())
        .ok_or_else(|| anyhow!("missing number field '{key}'"))
}

fn get_value<'a>(op: &'a Value, key: &str) -> Result<&'a Value> {
    op.get(key).ok_or_else(|| anyhow!("missing field '{key}'"))
}

fn rpe_mut(doc: &mut ChartDocument) -> Result<&mut RpeChart> {
    doc.rpe.as_mut().ok_or_else(|| anyhow!("not an RPE chart"))
}

fn official_mut(doc: &mut ChartDocument) -> Result<&mut OfficialChart> {
    doc.official.as_mut().ok_or_else(|| anyhow!("not an Official chart"))
}

fn number_value(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn triple_from(op: &Value, key: &str) -> Result<TripleValue> {
    let v = get_value(op, key)?;
    Ok(match v {
        Value::Array(_) => TripleValue::Array(v.as_array().cloned().unwrap_or_default()),
        Value::Number(n) => TripleValue::Number(n.as_f64().unwrap_or(0.0)),
        _ => bail!("'{key}' must be a beat triple or a number"),
    })
}

fn set_info(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    let info = &mut doc.info;
    match field {
        "name" => info.name = value.as_str().unwrap_or_default().to_string(),
        "difficulty" => info.difficulty = number_value(value),
        "level" => info.level = value.as_str().unwrap_or_default().to_string(),
        "charter" => info.charter = value.as_str().unwrap_or_default().to_string(),
        "composer" => info.composer = value.as_str().unwrap_or_default().to_string(),
        "illustrator" => info.illustrator = value.as_str().unwrap_or_default().to_string(),
        "chart" => info.chart = value.as_str().unwrap_or_default().to_string(),
        "music" => info.music = value.as_str().unwrap_or_default().to_string(),
        "illustration" => info.illustration = value.as_str().unwrap_or_default().to_string(),
        "unlockVideo" => info.unlock_video = value.as_str().map(str::to_string),
        "previewStart" => info.preview_start = number_value(value),
        "previewEnd" => info.preview_end = value.as_f64(),
        "aspectRatio" => info.aspect_ratio = number_value(value),
        "backgroundDim" => info.background_dim = number_value(value),
        "lineLength" => info.line_length = number_value(value),
        "offset" => info.offset = number_value(value),
        "tip" => info.tip = value.as_str().map(str::to_string),
        "tags" => info.tags = value.as_array().map(|a| a.iter().filter_map(|v| v.as_str()).map(str::to_string).collect()).unwrap_or_default(),
        "intro" => info.intro = value.as_str().unwrap_or_default().to_string(),
        "holdPartialCover" => info.hold_partial_cover = value.as_bool().unwrap_or(false),
        "format" => info.format = value.as_str().and_then(ChartFormat::from_name),
        "id" => info.id = value.as_i64(),
        "uploader" => info.uploader = value.as_i64(),
        other => bail!("unknown info field '{other}'"),
    }
    Ok(())
}

fn set_line(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(index)
                .ok_or_else(|| anyhow!("judge line {index} out of range"))?;
            match field {
                "name" => line.name = value.as_str().unwrap_or_default().to_string(),
                "texture" => line.texture = value.as_str().unwrap_or_default().to_string(),
                "father" => line.father = value.as_i64().filter(|v| *v >= 0),
                "bpmfactor" => line.bpmfactor = number_value(value),
                "isCover" => line.is_cover = if value.as_bool().unwrap_or(true) { 1 } else { 0 },
                "zOrder" => line.z_order = value.as_i64().unwrap_or(0),
                "anchor" => {
                    if let Some(a) = value.as_array() {
                        line.anchor = RpeAnchor::new(
                            a.first().and_then(|v| v.as_f64()).unwrap_or(0.5),
                            a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.5),
                        );
                    }
                }
                "rotateWithFather" => line.rotate_with_father = value.as_bool(),
                "attachUI" => line.attach_ui = value.as_str().map(str::to_string).filter(|s| !s.is_empty()),
                "isGif" => line.is_gif = value.as_bool().unwrap_or(false),
                other => bail!("unknown judge-line field '{other}'"),
            }
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(index)
                .ok_or_else(|| anyhow!("judge line {index} out of range"))?;
            match field {
                "bpm" => line.bpm = number_value(value),
                other => bail!("unknown Official judge-line field '{other}'"),
            }
        }
        ChartFormat::Pec => bail!("PEC lines are edited as text"),
    }
    Ok(())
}

fn add_line(doc: &mut ChartDocument, _op: &Value) -> Result<()> {
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let n = chart.judge_line_list.len();
            chart.judge_line_list.push(RpeJudgeLine {
                name: format!("Line {}", n + 1),
                texture: "line.png".into(),
                anchor: RpeAnchor::new(0.5, 0.5),
                bpmfactor: 1.0,
                is_cover: 1,
                event_layers: vec![Some(RpeEventLayer {
                    alpha_events: Some(vec![RpeEvent {
                        start: 255.0,
                        end: 255.0,
                        start_time: TripleValue::Array(vec![Value::from(0), Value::from(0), Value::from(1)]),
                        end_time: TripleValue::Array(vec![Value::from(0), Value::from(0), Value::from(1)]),
                        easing_type: 1,
                        easing_left: 0.0,
                        easing_right: 1.0,
                        ..Default::default()
                    }]),
                    ..Default::default()
                })],
                notes: Some(vec![]),
                ..Default::default()
            });
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            chart.judge_line_list.push(OfficialJudgeLine {
                bpm: chart.judge_line_list.first().map(|l| l.bpm).unwrap_or(120.0),
                ..Default::default()
            });
        }
        ChartFormat::Pec => bail!("PEC lines are edited as text"),
    }
    Ok(())
}

fn delete_line(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            if index >= chart.judge_line_list.len() {
                bail!("judge line {index} out of range");
            }
            chart.judge_line_list.remove(index);
            // Detach children that referenced the removed line and shift the
            // indices of the remaining father references.
            for line in &mut chart.judge_line_list {
                if let Some(f) = line.father {
                    if f as usize == index {
                        line.father = None;
                    } else if f as usize > index {
                        line.father = Some(f - 1);
                    }
                }
            }
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            if index >= chart.judge_line_list.len() {
                bail!("judge line {index} out of range");
            }
            chart.judge_line_list.remove(index);
        }
        ChartFormat::Pec => bail!("PEC lines are edited as text"),
    }
    Ok(())
}

fn set_note(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let note_index = get_usize(op, "index")?;
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            let note = line
                .notes
                .as_mut()
                .and_then(|n| n.get_mut(note_index))
                .ok_or_else(|| anyhow!("note {note_index} out of range"))?;
            match field {
                "kind" | "type" => note.kind = value.as_u64().unwrap_or(1) as u8,
                "above" => note.above = value.as_u64().unwrap_or(1) as u8,
                "alpha" => note.alpha = value.as_u64().unwrap_or(255) as u16,
                "startTime" => note.start_time = triple_from(op, "value")?,
                "endTime" => note.end_time = triple_from(op, "value")?,
                "positionX" => note.position_x = number_value(value),
                "size" => note.size = number_value(value),
                "speed" => note.speed = number_value(value),
                "isFake" => note.is_fake = if value.as_bool().unwrap_or(false) { 1 } else { 0 },
                "visibleTime" => note.visible_time = number_value(value),
                "yOffset" => note.y_offset = number_value(value),
                "hitsound" => note.hitsound = value.as_str().map(str::to_string),
                "judgeArea" => note.judge_area = number_value(value),
                "tint" | "color" => {
                    let c = RpeColor {
                        r: value.get(0).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                        g: value.get(1).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                        b: value.get(2).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                    };
                    if field == "tint" {
                        note.tint = Some(c);
                    } else {
                        note.color = Some(c);
                    }
                }
                "tintHitEffects" => {
                    note.tint_hit_effects = if value.is_null() {
                        None
                    } else {
                        Some(RpeColor {
                            r: value.get(0).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                            g: value.get(1).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                            b: value.get(2).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                        })
                    };
                }
                other => bail!("unknown RPE note field '{other}'"),
            }
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            // Direction lives in which array the note is in, so it has to be
            // handled before borrowing the note itself.
            if field == "above" {
                let want = value.as_bool().unwrap_or(true);
                let in_above = note_index < line.notes_above.len();
                if want != in_above {
                    let note = if in_above {
                        line.notes_above.remove(note_index)
                    } else {
                        line.notes_below.remove(note_index)
                    };
                    if want {
                        line.notes_above.push(note);
                    } else {
                        line.notes_below.push(note);
                    }
                }
                return Ok(());
            }
            let note = line
                .notes_above
                .get_mut(note_index)
                .or_else(|| line.notes_below.get_mut(note_index))
                .ok_or_else(|| anyhow!("note {note_index} out of range"))?;
            match field {
                "type" | "kind" => note.kind = value.as_u64().unwrap_or(1) as u8,
                "time" => note.time = number_value(value),
                "holdTime" => note.hold_time = number_value(value),
                "positionX" => note.position_x = number_value(value),
                "speed" => note.speed = number_value(value),
                "floorPosition" => note.floor_position = number_value(value),
                other => bail!("unknown Official note field '{other}'"),
            }
        }
        ChartFormat::Pec => bail!("PEC notes are edited as text"),
    }
    Ok(())
}

fn add_note(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let kind = get_str(op, "kind")?;
    let beat = get_f64(op, "beat")?;
    let x = op.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let above = op.get("above").and_then(|v| v.as_bool()).unwrap_or(true);
    let fake = op.get("fake").and_then(|v| v.as_bool()).unwrap_or(false);
    let speed = op.get("speed").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let size = op.get("size").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let alpha = op.get("alpha").and_then(|v| v.as_u64()).unwrap_or(255);
    let end_beat = op.get("endBeat").and_then(|v| v.as_f64()).unwrap_or(beat);
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            let kind_id = match kind {
                "tap" => 1,
                "hold" => 2,
                "flick" => 3,
                "drag" => 4,
                other => bail!("unknown note kind '{other}'"),
            };
            let notes = line.notes.get_or_insert_with(Vec::new);
            notes.push(RpeNote {
                kind: kind_id,
                above: if above { 1 } else { 0 },
                alpha: alpha as u16,
                start_time: TripleValue::Number(beat),
                end_time: TripleValue::Number(if kind_id == 2 { end_beat } else { beat }),
                position_x: x,
                size,
                speed,
                is_fake: if fake { 1 } else { 0 },
                visible_time: 999999.0,
                ..Default::default()
            });
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            let (kind_id, hold_ticks) = match kind {
                "tap" => (1, 0.0),
                "drag" => (2, 0.0),
                "hold" => (3, (end_beat - beat) * 32.0),
                "flick" => (4, 0.0),
                other => bail!("unknown note kind '{other}'"),
            };
            let note = OfficialNote {
                kind: kind_id,
                time: beat * 32.0,
                hold_time: hold_ticks,
                position_x: x,
                speed,
                floor_position: 0.0,
                ..Default::default()
            };
            if above {
                line.notes_above.push(note);
            } else {
                line.notes_below.push(note);
            }
        }
        ChartFormat::Pec => bail!("PEC notes are edited as text"),
    }
    Ok(())
}

fn delete_note(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let note_index = get_usize(op, "index")?;
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            let notes = line.notes.as_mut().ok_or_else(|| anyhow!("line has no notes"))?;
            if note_index >= notes.len() {
                bail!("note {note_index} out of range");
            }
            notes.remove(note_index);
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let line = chart
                .judge_line_list
                .get_mut(line_index)
                .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
            if note_index < line.notes_above.len() {
                line.notes_above.remove(note_index);
            } else if note_index - line.notes_above.len() < line.notes_below.len() {
                line.notes_below.remove(note_index - line.notes_above.len());
            } else {
                bail!("note {note_index} out of range");
            }
        }
        ChartFormat::Pec => bail!("PEC notes are edited as text"),
    }
    Ok(())
}

/// Event kinds addressable by the editor.
fn event_kind_index(kind: &str) -> Result<u8> {
    Ok(match kind {
        "alpha" => 0,
        "moveX" => 1,
        "moveY" => 2,
        "rotate" => 3,
        "speed" => 4,
        other => bail!("unknown event kind '{other}'"),
    })
}

fn layer_events_mut<'a>(layer: &'a mut RpeEventLayer, kind: &str) -> Result<&'a mut Vec<RpeEvent>> {
    Ok(match kind {
        "alpha" => layer.alpha_events.get_or_insert_with(Vec::new),
        "moveX" => layer.move_x_events.get_or_insert_with(Vec::new),
        "moveY" => layer.move_y_events.get_or_insert_with(Vec::new),
        "rotate" => layer.rotate_events.get_or_insert_with(Vec::new),
        other => bail!("'{other}' is not a normal RPE event kind"),
    })
}

fn set_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let layer_index = get_usize(op, "layer")?;
    let kind = get_str(op, "kind")?;
    let event_index = get_usize(op, "index")?;
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    let chart = rpe_mut(doc)?;
    let line = chart
        .judge_line_list
        .get_mut(line_index)
        .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
    let layer = line
        .event_layers
        .get_mut(layer_index)
        .and_then(|l| l.as_mut())
        .ok_or_else(|| anyhow!("event layer {layer_index} out of range"))?;
    let events = layer_events_mut(layer, kind)?;
    let e = events
        .get_mut(event_index)
        .ok_or_else(|| anyhow!("event {event_index} out of range"))?;
    match field {
        "startTime" => e.start_time = triple_from(op, "value")?,
        "endTime" => e.end_time = triple_from(op, "value")?,
        "start" => e.start = number_value(value),
        "end" => e.end = number_value(value),
        "easingType" => e.easing_type = value.as_i64().unwrap_or(1),
        "easingLeft" => e.easing_left = number_value(value),
        "easingRight" => e.easing_right = number_value(value),
        "bezier" => e.bezier = value.as_u64().unwrap_or(0) as u8,
        "bezierPoints" => {
            if let Some(a) = value.as_array() {
                for (i, slot) in e.bezier_points.iter_mut().enumerate() {
                    *slot = a.get(i).and_then(|v| v.as_f64()).unwrap_or(*slot);
                }
            }
        }
        "linkgroup" => e.linkgroup = number_value(value),
        other => bail!("unknown event field '{other}'"),
    }
    Ok(())
}

fn add_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let layer_index = get_usize(op, "layer")?;
    let kind = get_str(op, "kind")?;
    let start = op.get("start").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let end = op.get("end").and_then(|v| v.as_f64()).unwrap_or(start);
    let start_beat = op.get("startBeat").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let end_beat = op.get("endBeat").and_then(|v| v.as_f64()).unwrap_or(start_beat);
    let chart = rpe_mut(doc)?;
    let line = chart
        .judge_line_list
        .get_mut(line_index)
        .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
    let layer = line
        .event_layers
        .get_mut(layer_index)
        .and_then(|l| l.as_mut())
        .ok_or_else(|| anyhow!("event layer {layer_index} out of range"))?;
    if kind == "speed" {
        let events = layer.speed_events.get_or_insert_with(Vec::new);
        events.push(RpeSpeedEvent {
            start_time: TripleValue::Number(start_beat),
            end_time: TripleValue::Number(end_beat),
            start,
            end,
            ..Default::default()
        });
    } else {
        let events = layer_events_mut(layer, kind)?;
        events.push(RpeEvent {
            start_time: TripleValue::Number(start_beat),
            end_time: TripleValue::Number(end_beat),
            start,
            end,
            easing_type: 1,
            easing_left: 0.0,
            easing_right: 1.0,
            ..Default::default()
        });
    }
    Ok(())
}

fn delete_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let layer_index = get_usize(op, "layer")?;
    let kind = get_str(op, "kind")?;
    let event_index = get_usize(op, "index")?;
    let chart = rpe_mut(doc)?;
    let line = chart
        .judge_line_list
        .get_mut(line_index)
        .ok_or_else(|| anyhow!("judge line {line_index} out of range"))?;
    let layer = line
        .event_layers
        .get_mut(layer_index)
        .and_then(|l| l.as_mut())
        .ok_or_else(|| anyhow!("event layer {layer_index} out of range"))?;
    if kind == "speed" {
        let events = layer.speed_events.get_or_insert_with(Vec::new);
        if event_index >= events.len() {
            bail!("event {event_index} out of range");
        }
        events.remove(event_index);
    } else {
        let events = layer_events_mut(layer, kind)?;
        if event_index >= events.len() {
            bail!("event {event_index} out of range");
        }
        events.remove(event_index);
    }
    Ok(())
}

fn set_block(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    match doc.format {
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let block = chart
                .block_area_list
                .get_mut(index)
                .ok_or_else(|| anyhow!("block area {index} out of range"))?;
            match field {
                "appearTime" => block.appear_time = number_value(value),
                "enableTime" => block.enable_time = number_value(value),
                "disableTime" => block.disable_time = number_value(value),
                "disappearTime" => block.disappear_time = number_value(value),
                "isSubtract" => block.is_subtract = value.as_bool().unwrap_or(false),
                "topRightPercentage" => {
                    block.top_right_percentage = RpeAnchor::new(
                        value.get("x").and_then(|v| v.as_f64()).unwrap_or(0.5),
                        value.get("y").and_then(|v| v.as_f64()).unwrap_or(0.5),
                    )
                }
                "bottomLeftPercentage" => {
                    block.bottom_left_percentage = RpeAnchor::new(
                        value.get("x").and_then(|v| v.as_f64()).unwrap_or(0.5),
                        value.get("y").and_then(|v| v.as_f64()).unwrap_or(0.5),
                    )
                }
                other => bail!("unknown block-area field '{other}'"),
            }
        }
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let blocks = chart.block_area_list.as_mut().ok_or_else(|| anyhow!("chart has no block areas"))?;
            let block = blocks.get_mut(index).ok_or_else(|| anyhow!("block area {index} out of range"))?;
            match field {
                "appearTime" => block.appear_time = triple_from(op, "value")?,
                "disappearTime" => block.disappear_time = triple_from(op, "value")?,
                "isInvert" => block.is_invert = value.as_bool().unwrap_or(false),
                "bottomLeft" => block.bottom_left = RpeAnchor::new(
                    value.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    value.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
                ),
                "topRight" => block.top_right = RpeAnchor::new(
                    value.get("x").and_then(|v| v.as_f64()).unwrap_or(1.0),
                    value.get("y").and_then(|v| v.as_f64()).unwrap_or(1.0),
                ),
                other => bail!("unknown RPE block-area field '{other}'"),
            }
        }
        ChartFormat::Pec => bail!("PEC has no block areas"),
    }
    Ok(())
}

fn add_block(doc: &mut ChartDocument, _op: &Value) -> Result<()> {
    match doc.format {
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let appear = chart.block_area_list.last().map(|b| b.disappear_time).unwrap_or(0.0);
            chart.block_area_list.push(OfficialBlockArea {
                top_right_percentage: RpeAnchor::new(0.55, 0.55),
                bottom_left_percentage: RpeAnchor::new(0.45, 0.45),
                appear_time: appear,
                enable_time: appear,
                disable_time: appear + 1.0,
                disappear_time: appear + 1.0,
                ..Default::default()
            });
        }
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            chart.block_area_list.get_or_insert_with(Vec::new).push(RpeBlockArea {
                bottom_left: RpeAnchor::new(0.45, 0.45),
                top_right: RpeAnchor::new(0.55, 0.55),
                appear_time: TripleValue::Number(0.0),
                disappear_time: TripleValue::Number(0.0),
                ..Default::default()
            });
        }
        ChartFormat::Pec => bail!("PEC has no block areas"),
    }
    Ok(())
}

fn delete_block(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    match doc.format {
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            if index >= chart.block_area_list.len() {
                bail!("block area {index} out of range");
            }
            chart.block_area_list.remove(index);
        }
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let blocks = chart.block_area_list.as_mut().ok_or_else(|| anyhow!("chart has no block areas"))?;
            if index >= blocks.len() {
                bail!("block area {index} out of range");
            }
            blocks.remove(index);
        }
        ChartFormat::Pec => bail!("PEC has no block areas"),
    }
    Ok(())
}

fn set_bpm(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    let bpm = get_f64(op, "bpm")?;
    if !bpm.is_finite() || bpm <= 0.0 {
        bail!("BPM must be a positive number");
    }
    match doc.format {
        ChartFormat::Rpe => {
            let chart = rpe_mut(doc)?;
            let item = chart.bpm_list.get_mut(index).ok_or_else(|| anyhow!("BPM index {index} out of range"))?;
            item.bpm = bpm;
        }
        ChartFormat::Phigros => {
            let chart = official_mut(doc)?;
            let line = chart.judge_line_list.get_mut(index).ok_or_else(|| anyhow!("judge line {index} out of range"))?;
            line.bpm = bpm;
        }
        ChartFormat::Pec => bail!("PEC BPM is edited as text"),
    }
    Ok(())
}

fn add_bpm(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let beat = get_f64(op, "beat")?;
    let bpm = get_f64(op, "bpm")?;
    if !bpm.is_finite() || bpm <= 0.0 {
        bail!("BPM must be a positive number");
    }
    if beat < 0.0 {
        bail!("BPM beat must be non-negative");
    }
    let chart = rpe_mut(doc)?;
    chart.bpm_list.push(RpeBpmItem {
        bpm,
        start_time: TripleValue::Number(beat),
        ..Default::default()
    });
    chart.bpm_list.sort_by(|a, b| a.start_time.beats().partial_cmp(&b.start_time.beats()).unwrap_or(std::cmp::Ordering::Equal));
    Ok(())
}

fn set_extra(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    let extra = doc.extra.get_or_insert_with(ExtraChart::default);
    match field {
        "bpm" => {
            extra.bpm = serde_json::from_value::<ExtraBpm>(value.clone()).context("invalid extra.bpm")?;
        }
        other => bail!("unknown extra field '{other}'"),
    }
    Ok(())
}

fn add_effect(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let shader = get_str(op, "shader")?.to_string();
    let extra = doc.extra.get_or_insert_with(ExtraChart::default);
    extra.effects.push(ExtraEffect {
        shader,
        ..Default::default()
    });
    Ok(())
}

fn delete_effect(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    let extra = doc.extra.as_mut().ok_or_else(|| anyhow!("chart has no extra.json"))?;
    if index >= extra.effects.len() {
        bail!("effect {index} out of range");
    }
    extra.effects.remove(index);
    Ok(())
}

fn add_video(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let path = get_str(op, "path")?.to_string();
    let extra = doc.extra.get_or_insert_with(ExtraChart::default);
    extra.videos.push(ExtraVideo {
        path,
        scale: "cropCenter".into(),
        ..Default::default()
    });
    Ok(())
}

fn delete_video(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let index = get_usize(op, "index")?;
    let extra = doc.extra.as_mut().ok_or_else(|| anyhow!("chart has no extra.json"))?;
    if index >= extra.videos.len() {
        bail!("video {index} out of range");
    }
    extra.videos.remove(index);
    Ok(())
}

/// Replace the whole chart body with a raw JSON value (used by the PEC text
/// editor and by format conversion previews).
fn set_raw(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let value = get_value(op, "value")?;
    match doc.format {
        ChartFormat::Rpe => {
            doc.rpe = Some(serde_json::from_value::<RpeChart>(value.clone()).context("invalid RPE chart")?);
        }
        ChartFormat::Phigros => {
            doc.official = Some(serde_json::from_value::<OfficialChart>(value.clone()).context("invalid Official chart")?);
        }
        ChartFormat::Pec => {
            let text = value.as_str().unwrap_or_default().to_string();
            crate::pec::parse_pec(&text).context("invalid PEC text")?;
            doc.pec = Some(PecChart { lines: text.lines().map(str::to_string).collect() });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn add_and_set_note() {
        let mut doc = ChartDocument::new_rpe();
        apply_edit(&mut doc, &json!({"cmd":"add_note","line":0,"kind":"tap","beat":4.0,"x":100.0})).unwrap();
        let notes = doc.rpe.as_ref().unwrap().judge_line_list[0].notes.as_ref().unwrap();
        assert_eq!(notes.len(), 1);
        apply_edit(&mut doc, &json!({"cmd":"set_note","line":0,"index":0,"field":"positionX","value":200.0})).unwrap();
        assert_eq!(doc.rpe.as_ref().unwrap().judge_line_list[0].notes.as_ref().unwrap()[0].position_x, 200.0);
        apply_edit(&mut doc, &json!({"cmd":"delete_note","line":0,"index":0})).unwrap();
        assert_eq!(doc.note_count(), 0);
    }

    #[test]
    fn unknown_field_is_an_error_not_a_silent_drop() {
        let mut doc = ChartDocument::new_rpe();
        let err = apply_edit(&mut doc, &json!({"cmd":"set_note","line":0,"index":0,"field":"nope","value":1}));
        assert!(err.is_err());
    }

    #[test]
    fn deleting_a_line_rebinds_father_references() {
        let mut doc = ChartDocument::new_rpe();
        apply_edit(&mut doc, &json!({"cmd":"add_line"})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"add_line"})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"set_line","index":1,"field":"father","value":0})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"set_line","index":2,"field":"father","value":1})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"delete_line","index":0})).unwrap();
        let lines = &doc.rpe.as_ref().unwrap().judge_line_list;
        assert_eq!(lines.len(), 2);
        // Former line 1 (father 0) now has no father; former line 2 (father 1)
        // now points at index 0.
        assert_eq!(lines[0].father, None);
        assert_eq!(lines[1].father, Some(0));
    }

    #[test]
    fn add_event_and_bpm() {
        let mut doc = ChartDocument::new_rpe();
        apply_edit(&mut doc, &json!({"cmd":"add_event","line":0,"layer":0,"kind":"moveX","startBeat":0.0,"endBeat":4.0,"start":0.0,"end":100.0})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"set_event","line":0,"layer":0,"kind":"moveX","index":0,"field":"easingType","value":4})).unwrap();
        apply_edit(&mut doc, &json!({"cmd":"add_bpm","beat":16.0,"bpm":180.0})).unwrap();
        let chart = doc.rpe.as_ref().unwrap();
        assert_eq!(chart.judge_line_list[0].event_layers[0].as_ref().unwrap().move_x_events.as_ref().unwrap()[0].easing_type, 4);
        assert_eq!(chart.bpm_list.len(), 2);
    }

    #[test]
    fn official_note_direction_moves_between_arrays() {
        let mut doc = ChartDocument::new_official();
        {
            let chart = doc.official.as_mut().unwrap();
            chart.judge_line_list[0].notes_above.push(OfficialNote {
                kind: 1,
                time: 32.0,
                ..Default::default()
            });
        }
        apply_edit(
            &mut doc,
            &json!({"cmd":"set_note","line":0,"index":0,"field":"above","value":false}),
        )
        .unwrap();
        let line = &doc.official.as_ref().unwrap().judge_line_list[0];
        assert!(line.notes_above.is_empty());
        assert_eq!(line.notes_below.len(), 1);
    }

    #[test]
    fn batch_applies_in_order() {
        let mut doc = ChartDocument::new_rpe();
        apply_batch(
            &mut doc,
            &json!([
                {"cmd":"add_note","line":0,"kind":"hold","beat":1.0,"endBeat":3.0,"x":0.0},
                {"cmd":"set_note","line":0,"index":0,"field":"positionX","value":50.0}
            ]),
        )
        .unwrap();
        let notes = doc.rpe.as_ref().unwrap().judge_line_list[0].notes.as_ref().unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].position_x, 50.0);
    }

    #[test]
    fn bpm_rejects_non_positive() {
        let mut doc = ChartDocument::new_rpe();
        assert!(apply_edit(&mut doc, &json!({"cmd":"set_bpm","index":0,"bpm":0.0})).is_err());
    }
}

// ---------------------------------------------------------------------------
// Controls (RPE)
// ---------------------------------------------------------------------------

fn control_list_mut<'a>(line: &'a mut RpeJudgeLine, field: &str) -> Result<&'a mut Vec<RpeCtrlEvent>> {
    Ok(match field {
        "alpha" => &mut line.alpha_control,
        "size" => &mut line.size_control,
        "pos" => &mut line.pos_control,
        "y" => &mut line.y_control,
        "skew" => &mut line.skew_control,
        other => bail!("unknown control field '{other}'"),
    })
}

fn control_key(field: &str) -> &'static str {
    match field {
        "alpha" => "alpha",
        "size" => "size",
        "pos" => "pos",
        "y" => "y",
        "skew" => "skew",
        _ => "alpha",
    }
}

fn add_control(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let field = get_str(op, "field")?;
    let x = get_f64(op, "x")?;
    let value = op.get("value").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let easing = op.get("easing").and_then(|v| v.as_u64()).unwrap_or(1) as u8;
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let list = control_list_mut(line, field)?;
    let mut map = BTreeMap::new();
    map.insert(control_key(field).to_string(), value);
    list.push(RpeCtrlEvent {
        easing,
        x,
        value: map,
        ..Default::default()
    });
    list.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    Ok(())
}

fn set_control(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let field = get_str(op, "field")?;
    let index = get_usize(op, "index")?;
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let list = control_list_mut(line, field)?;
    let key = control_key(field);
    let item = list.get_mut(index).ok_or_else(|| anyhow!("control {index} out of range"))?;
    if let Some(v) = op.get("x").and_then(|v| v.as_f64()) {
        item.x = v;
    }
    if let Some(v) = op.get("value").and_then(|v| v.as_f64()) {
        item.value.insert(key.to_string(), v);
    }
    if let Some(v) = op.get("easing").and_then(|v| v.as_u64()) {
        item.easing = v as u8;
    }
    list.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    Ok(())
}

fn delete_control(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let field = get_str(op, "field")?;
    let index = get_usize(op, "index")?;
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let list = control_list_mut(line, field)?;
    if index >= list.len() {
        bail!("control {index} out of range");
    }
    list.remove(index);
    Ok(())
}

// ---------------------------------------------------------------------------
// Extended / storyboard events (RPE)
// ---------------------------------------------------------------------------

fn ext_list_mut<'a>(ext: &'a mut RpeExtendedEvents, kind: &str) -> Result<&'a mut Vec<RpeEvent>> {
    Ok(match kind {
        "scaleX" => ext.scale_x_events.get_or_insert_with(Vec::new),
        "scaleY" => ext.scale_y_events.get_or_insert_with(Vec::new),
        "incline" => ext.incline_events.get_or_insert_with(Vec::new),
        "paint" => ext.paint_events.get_or_insert_with(Vec::new),
        "gif" => ext.gif_events.get_or_insert_with(Vec::new),
        other => bail!("'{other}' is not a numeric extended event kind"),
    })
}

fn add_ext_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let kind = get_str(op, "kind")?;
    let start_beat = op.get("startBeat").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let end_beat = op.get("endBeat").and_then(|v| v.as_f64()).unwrap_or(start_beat);
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let ext = line.extended.get_or_insert_with(RpeExtendedEvents::default);
    match kind {
        "text" => {
            let start = op.get("start").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let end = op.get("end").and_then(|v| v.as_str()).unwrap_or(&start).to_string();
            ext.text_events.get_or_insert_with(Vec::new).push(RpeTextEvent {
                start_time: TripleValue::Number(start_beat),
                end_time: TripleValue::Number(end_beat),
                start,
                end,
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                font: op.get("font").and_then(|v| v.as_str()).map(str::to_string),
                ..Default::default()
            });
        }
        "color" => {
            let parse = |v: Option<&Value>, default: [u8; 3]| -> [u8; 3] {
                match v.and_then(|v| v.as_array()) {
                    Some(a) => [
                        a.first().and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                        a.get(1).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                        a.get(2).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
                    ],
                    None => default,
                }
            };
            let start = parse(op.get("start"), [255, 255, 255]);
            let end = parse(op.get("end"), start);
            ext.color_events.get_or_insert_with(Vec::new).push(RpeColorEvent {
                start_time: TripleValue::Number(start_beat),
                end_time: TripleValue::Number(end_beat),
                start,
                end,
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                ..Default::default()
            });
        }
        other => {
            let list = ext_list_mut(ext, other)?;
            list.push(RpeEvent {
                start_time: TripleValue::Number(start_beat),
                end_time: TripleValue::Number(end_beat),
                start: op.get("start").and_then(|v| v.as_f64()).unwrap_or(1.0),
                end: op.get("end").and_then(|v| v.as_f64()).unwrap_or(1.0),
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                ..Default::default()
            });
        }
    }
    Ok(())
}

fn delete_ext_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let kind = get_str(op, "kind")?;
    let index = get_usize(op, "index")?;
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let ext = line.extended.as_mut().ok_or_else(|| anyhow!("line has no extended events"))?;
    match kind {
        "text" => {
            let list = ext.text_events.as_mut().ok_or_else(|| anyhow!("no text events"))?;
            if index >= list.len() { bail!("text event {index} out of range"); }
            list.remove(index);
        }
        "color" => {
            let list = ext.color_events.as_mut().ok_or_else(|| anyhow!("no color events"))?;
            if index >= list.len() { bail!("color event {index} out of range"); }
            list.remove(index);
        }
        other => {
            let list = ext_list_mut(ext, other)?;
            if index >= list.len() { bail!("event {index} out of range"); }
            list.remove(index);
        }
    }
    Ok(())
}

fn set_ext_event(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let line_index = get_usize(op, "line")?;
    let kind = get_str(op, "kind")?;
    let index = get_usize(op, "index")?;
    let field = get_str(op, "field")?;
    let value = get_value(op, "value")?;
    let chart = rpe_mut(doc)?;
    let line = chart.judge_line_list.get_mut(line_index).ok_or_else(|| anyhow!("line out of range"))?;
    let ext = line.extended.as_mut().ok_or_else(|| anyhow!("line has no extended events"))?;
    match kind {
        "text" => {
            let list = ext.text_events.as_mut().ok_or_else(|| anyhow!("no text events"))?;
            let e = list.get_mut(index).ok_or_else(|| anyhow!("text event out of range"))?;
            match field {
                "start" => e.start = value.as_str().unwrap_or_default().to_string(),
                "end" => e.end = value.as_str().unwrap_or_default().to_string(),
                "font" => e.font = value.as_str().map(str::to_string),
                "startBeat" => e.start_time = triple_from(op, "value")?,
                "endBeat" => e.end_time = triple_from(op, "value")?,
                "easingType" => e.easing_type = value.as_i64().unwrap_or(1),
                other => bail!("unknown text-event field '{other}'"),
            }
        }
        "color" => {
            let list = ext.color_events.as_mut().ok_or_else(|| anyhow!("no color events"))?;
            let e = list.get_mut(index).ok_or_else(|| anyhow!("color event out of range"))?;
            match field {
                "start" => e.start = rgb_from(value),
                "end" => e.end = rgb_from(value),
                "startBeat" => e.start_time = triple_from(op, "value")?,
                "endBeat" => e.end_time = triple_from(op, "value")?,
                "easingType" => e.easing_type = value.as_i64().unwrap_or(1),
                other => bail!("unknown color-event field '{other}'"),
            }
        }
        other => {
            let list = ext_list_mut(ext, other)?;
            let e = list.get_mut(index).ok_or_else(|| anyhow!("event out of range"))?;
            match field {
                "start" => e.start = number_value(value),
                "end" => e.end = number_value(value),
                "startBeat" => e.start_time = triple_from(op, "value")?,
                "endBeat" => e.end_time = triple_from(op, "value")?,
                "easingType" => e.easing_type = value.as_i64().unwrap_or(1),
                other => bail!("unknown extended-event field '{other}'"),
            }
        }
    }
    Ok(())
}

fn rgb_from(value: &Value) -> [u8; 3] {
    let a = value.as_array();
    [
        a.and_then(|a| a.first()).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
        a.and_then(|a| a.get(1)).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
        a.and_then(|a| a.get(2)).and_then(|v| v.as_u64()).unwrap_or(255) as u8,
    ]
}

/// Batch tools over the whole chart. These are editor helpers, not chart
/// fields: they rewrite existing notes.
fn batch(doc: &mut ChartDocument, op: &Value) -> Result<()> {
    let action = get_str(op, "action")?;
    match action {
        "shift" => {
            let beats = op.get("beats").and_then(|v| v.as_f64()).unwrap_or(0.0);
            match doc.format {
                ChartFormat::Rpe => {
                    let chart = rpe_mut(doc)?;
                    for line in &mut chart.judge_line_list {
                        if let Some(notes) = &mut line.notes {
                            for n in notes {
                                n.start_time = TripleValue::Number(n.start_time.beats() + beats);
                                n.end_time = TripleValue::Number(n.end_time.beats() + beats);
                            }
                        }
                    }
                }
                ChartFormat::Phigros => {
                    let chart = official_mut(doc)?;
                    for line in &mut chart.judge_line_list {
                        for n in &mut line.notes_above {
                            n.time += beats * 32.0;
                        }
                        for n in &mut line.notes_below {
                            n.time += beats * 32.0;
                        }
                    }
                }
                ChartFormat::Pec => bail!("PEC is edited as text"),
            }
        }
        "mirrorX" => {
            match doc.format {
                ChartFormat::Rpe => {
                    let chart = rpe_mut(doc)?;
                    for line in &mut chart.judge_line_list {
                        if let Some(notes) = &mut line.notes {
                            for n in notes {
                                n.position_x = -n.position_x;
                            }
                        }
                    }
                }
                ChartFormat::Phigros => {
                    let chart = official_mut(doc)?;
                    for line in &mut chart.judge_line_list {
                        for n in line.notes_above.iter_mut().chain(line.notes_below.iter_mut()) {
                            n.position_x = -n.position_x;
                        }
                    }
                }
                ChartFormat::Pec => bail!("PEC is edited as text"),
            }
        }
        "quantize" => {
            let step = op.get("step").and_then(|v| v.as_f64()).unwrap_or(0.25);
            if step <= 0.0 {
                bail!("quantize step must be positive");
            }
            match doc.format {
                ChartFormat::Rpe => {
                    let chart = rpe_mut(doc)?;
                    for line in &mut chart.judge_line_list {
                        if let Some(notes) = &mut line.notes {
                            for n in notes {
                                let start = (n.start_time.beats() / step).round() * step;
                                let end = (n.end_time.beats() / step).round() * step;
                                n.start_time = TripleValue::Number(start);
                                n.end_time = TripleValue::Number(end.max(start));
                            }
                        }
                    }
                }
                ChartFormat::Phigros => {
                    let chart = official_mut(doc)?;
                    let ticks = (step * 32.0).max(1.0);
                    for line in &mut chart.judge_line_list {
                        for n in line.notes_above.iter_mut().chain(line.notes_below.iter_mut()) {
                            n.time = (n.time / ticks).round() * ticks;
                            n.hold_time = (n.hold_time / ticks).round() * ticks;
                        }
                    }
                }
                ChartFormat::Pec => bail!("PEC is edited as text"),
            }
        }
        other => bail!("unknown batch action '{other}'"),
    }
    Ok(())
}
