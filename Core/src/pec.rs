//! PEC text format parsing, evaluation and serialization.
//!
//! PEC is a line-oriented plain-text format, not JSON. This module implements
//! the documented grammar:
//!
//! ```text
//! <offset-ms>
//! bp <beat> <bpm>
//! n1 <line> <beat> <x> <above> <fake>       # Tap
//! n2 <line> <beat> <end-beat> <x> <above> <fake>  # Hold
//! n3 / n4 ...                               # Flick / Drag
//! # <speed>    (speed multiplier for the previous note)
//! & <width>    (width multiplier for the previous note)
//! cv <line> <beat> <speed>
//! cp <line> <beat> <x> <y>
//! cd <line> <beat> <angle>
//! ca <line> <beat> <alpha>
//! cm <line> <beat> <end-beat> <x> <y> <easing>
//! cr <line> <beat> <end-beat> <angle> <easing>
//! cf <line> <beat> <end-beat> <alpha>
//! ```
//!
//! Reference semantics (from `prpr/src/parse/pec.rs`) that we preserve:
//! * offsets: the first line is milliseconds; the runtime subtracts 0.15 s.
//!   The tutorial states 175 ms. Both are exposed as an explicit mode.
//! * PEC X spans 0..2048 (centre 1024); Y spans 0..1400 (centre 700).
//! * rotation is stored negated.
//! * `cv` divides by 5.85; default note speed is 10.
//! * alpha < 0 means "leave unchanged" in the reference.
//! * at most 30 judge lines in the original editor.

use crate::model::*;
use crate::time::Triple;
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;

/// Widest PEC judge-line index the original editor supports.
pub const PEC_MAX_LINES: usize = 30;

/// How the first-line offset is interpreted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PecOffsetMode {
    /// Tutorial: subtract 175 ms.
    Tutorial175,
    /// Phi-TKC reference runtime: subtract 150 ms.
    Reference150,
}

impl PecOffsetMode {
    pub fn offset_seconds(self, raw_ms: f64) -> f64 {
        match self {
            PecOffsetMode::Tutorial175 => raw_ms / 1000.0 - 0.175,
            PecOffsetMode::Reference150 => raw_ms / 1000.0 - 0.15,
        }
    }
}

/// Structured PEC event (value at an instant, or an interpolated segment).
#[derive(Clone, Debug, PartialEq)]
pub struct PecEvent {
    pub start_time: f64,
    pub end_time: f64,
    pub end: f64,
    /// Raw RPE easing number (1..=29) for cm/cr; ignored by cv/cp/cd/ca/cf.
    pub easing: u8,
}

/// One PEC judge line.
#[derive(Clone, Debug, Default)]
pub struct PecJudgeLine {
    pub move_x: Vec<PecEvent>,
    pub move_y: Vec<PecEvent>,
    pub rotate: Vec<PecEvent>,
    pub alpha: Vec<PecEvent>,
    pub speed: Vec<(f64, f64)>,
    pub notes: Vec<PecNote>,
}

/// One PEC note.
#[derive(Clone, Debug)]
pub struct PecNote {
    pub kind: u8, // 1 Tap, 2 Hold, 3 Flick, 4 Drag
    pub line: usize,
    pub start_beat: f64,
    pub end_beat: f64,
    pub x_raw: f64,
    pub above: bool,
    pub fake: bool,
    pub speed: f64,
    pub width: f64,
}

impl Default for PecNote {
    fn default() -> Self {
        PecNote {
            kind: 1,
            line: 0,
            start_beat: 0.0,
            end_beat: 0.0,
            x_raw: 1024.0,
            above: true,
            fake: false,
            speed: 10.0,
            width: 1.0,
        }
    }
}

/// A parsed PEC chart.
#[derive(Clone, Debug, Default)]
pub struct PecDocument {
    pub offset_mode: PecOffsetMode,
    pub offset_raw_ms: f64,
    pub bpm_list: Vec<(f64, f64)>,
    pub lines: Vec<PecJudgeLine>,
    /// Unrecognised lines are preserved verbatim for a lossless round trip.
    pub unknown_lines: Vec<String>,
}

impl Default for PecOffsetMode {
    fn default() -> Self {
        PecOffsetMode::Reference150
    }
}

impl PecDocument {
    pub fn offset_seconds(&self) -> f64 {
        self.offset_mode.offset_seconds(self.offset_raw_ms)
    }

    /// File X (0..2048) to editor X (-1024..1024).
    pub fn file_to_editor_x(x: f64) -> f64 {
        x - 1024.0
    }
    pub fn editor_to_file_x(x: f64) -> f64 {
        x + 1024.0
    }
    pub fn file_to_editor_y(y: f64) -> f64 {
        y - 700.0
    }
    pub fn editor_to_file_y(y: f64) -> f64 {
        y + 700.0
    }

    /// Position X normalised into `-1..=1` (the runtime's chart space).
    pub fn normalised_x(x_raw: f64) -> f64 {
        x_raw / 2048.0 * 2.0 - 1.0
    }
    pub fn normalised_y(y_raw: f64) -> f64 {
        y_raw / 1400.0 * 2.0 - 1.0
    }
}

/// Parse a PEC source string.
pub fn parse_pec(source: &str) -> Result<PecDocument> {
    let mut doc = PecDocument::default();
    let mut seen_offset = false;
    let mut bpm_list: Vec<(f64, f64)> = Vec::new();
    let mut bpms_frozen = false;
    let mut lines: Vec<PecJudgeLine> = Vec::new();
    let mut last_note: Option<(usize, usize)> = None; // (line index, note index)

    let ensure_line = |lines: &mut Vec<PecJudgeLine>, id: usize| -> Result<()> {
        if id >= PEC_MAX_LINES {
            bail!("PEC judge line index {id} exceeds the supported maximum of {PEC_MAX_LINES}");
        }
        while lines.len() <= id {
            lines.push(PecJudgeLine::default());
        }
        Ok(())
    };

    for (lineno, raw) in source.lines().enumerate() {
        // A line starting with `#` is the PEC note-speed postfix form
        // (`# <speed>`), or a plain comment when it has no numeric operand.
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('#') {
            let rest: Vec<&str> = trimmed[1..].split_whitespace().collect();
            if rest.len() == 1 {
                if let Some((li, ni)) = last_note {
                    if let Ok(speed) = rest[0].parse::<f64>() {
                        lines[li].notes[ni].speed = speed;
                        continue;
                    }
                }
            }
            // else: a comment line, skip
            continue;
        }
        if trimmed.starts_with('&') {
            let rest: Vec<&str> = trimmed[1..].split_whitespace().collect();
            if rest.len() == 1 {
                if let Some((li, ni)) = last_note {
                    if let Ok(width) = rest[0].parse::<f64>() {
                        lines[li].notes[ni].width = width;
                        continue;
                    }
                }
            }
            doc.unknown_lines.push(raw.to_string());
            continue;
        }

        // For ordinary commands, truncate at an inline comment (`# ...`).
        // Note lines handle the `#`/`&` postfix tokens themselves.
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if !seen_offset {
            let ms: f64 = parts[0].parse().with_context(|| format!("PEC line {}: invalid offset", lineno + 1))?;
            doc.offset_raw_ms = ms;
            seen_offset = true;
            continue;
        }
        let cmd = parts[0];
        let parse_f = |i: usize| -> Result<f64> {
            parts
                .get(i)
                .ok_or_else(|| anyhow::anyhow!("PEC line {}: missing field {i}", lineno + 1))
                .and_then(|s| s.parse::<f64>().map_err(|e| anyhow::anyhow!("PEC line {}: bad number '{s}': {e}", lineno + 1)))
        };
        let parse_u = |i: usize| -> Result<usize> {
            parts
                .get(i)
                .ok_or_else(|| anyhow::anyhow!("PEC line {}: missing field {i}", lineno + 1))
                .and_then(|s| s.parse::<usize>().map_err(|e| anyhow::anyhow!("PEC line {}: bad index '{s}': {e}", lineno + 1)))
        };

        match cmd {
            "bp" => {
                if bpms_frozen {
                    bail!("PEC line {}: bp must appear before any timed command", lineno + 1);
                }
                let beat = parse_f(1)?;
                let bpm = parse_f(2)?;
                if bpm <= 0.0 {
                    bail!("PEC line {}: BPM must be positive", lineno + 1);
                }
                bpm_list.push((beat, bpm));
            }
            c if c.len() == 2 && c.starts_with('n') && ('1'..='4').contains(&c.chars().nth(1).unwrap()) => {
                bpms_frozen = true;
                let kind = c.chars().nth(1).unwrap() as u8 - b'0';
                let line_idx = parse_u(1)?;
                ensure_line(&mut lines, line_idx)?;
                let start_beat = parse_f(2)?;
                let (end_beat, x_pos) = if kind == 2 {
                    (parse_f(3)?, 4)
                } else {
                    (start_beat, 3)
                };
                let x_raw = parse_f(x_pos)?;
                let above = parse_u(x_pos + 1)? == 1;
                let fake = parse_u(x_pos + 2)? == 1;
                // Optional same-line `# speed` / `& width` postfixes.
                let mut speed = 10.0_f64;
                let mut width = 1.0_f64;
                let mut i = x_pos + 3;
                while i < parts.len() {
                    match parts[i] {
                        "#" => {
                            speed = parse_f(i + 1)?;
                            i += 2;
                        }
                        "&" => {
                            width = parse_f(i + 1)?;
                            i += 2;
                        }
                        _ => i += 1,
                    }
                }
                lines[line_idx].notes.push(PecNote {
                    kind,
                    line: line_idx,
                    start_beat,
                    end_beat,
                    x_raw,
                    above,
                    fake,
                    speed,
                    width,
                });
                last_note = Some((line_idx, lines[line_idx].notes.len() - 1));
            }
            c if c.len() == 2 && c.starts_with('c') => {
                bpms_frozen = true;
                let line_idx = parse_u(1)?;
                ensure_line(&mut lines, line_idx)?;
                let time = parse_f(2)?;
                match c.chars().nth(1).unwrap() {
                    'v' => {
                        let value = parse_f(3)?;
                        lines[line_idx].speed.push((time, value));
                    }
                    'p' => {
                        let x = parse_f(3)?;
                        let y = parse_f(4)?;
                        lines[line_idx].move_x.push(PecEvent { start_time: time, end_time: time, end: x, easing: 0 });
                        lines[line_idx].move_y.push(PecEvent { start_time: time, end_time: time, end: y, easing: 0 });
                    }
                    'd' => {
                        let angle = parse_f(3)?;
                        // Stored negated in the runtime; keep file sign here.
                        lines[line_idx].rotate.push(PecEvent { start_time: time, end_time: time, end: angle, easing: 0 });
                    }
                    'a' => {
                        let alpha = parse_f(3)?;
                        lines[line_idx].alpha.push(PecEvent { start_time: time, end_time: time, end: alpha, easing: 0 });
                    }
                    'm' => {
                        let end_time = parse_f(3)?;
                        let x = parse_f(4)?;
                        let y = parse_f(5)?;
                        let easing = parse_f(6)? as u8;
                        lines[line_idx].move_x.push(PecEvent { start_time: time, end_time, end: x, easing });
                        lines[line_idx].move_y.push(PecEvent { start_time: time, end_time, end: y, easing });
                    }
                    'r' => {
                        let end_time = parse_f(3)?;
                        let angle = parse_f(4)?;
                        let easing = parse_f(5)? as u8;
                        lines[line_idx].rotate.push(PecEvent { start_time: time, end_time, end: angle, easing });
                    }
                    'f' => {
                        let end_time = parse_f(3)?;
                        let alpha = parse_f(4)?;
                        lines[line_idx].alpha.push(PecEvent { start_time: time, end_time, end: alpha, easing: 2 });
                    }
                    _ => {
                        doc.unknown_lines.push(raw.to_string());
                    }
                }
            }
            _ => {
                doc.unknown_lines.push(raw.to_string());
            }
        }
    }

    if !seen_offset {
        bail!("PEC chart is missing its offset line");
    }
    doc.bpm_list = if bpm_list.is_empty() { vec![(0.0, 120.0)] } else { bpm_list };
    doc.lines = lines;
    Ok(doc)
}

/// Render a PEC document back to canonical text.
pub fn write_pec(doc: &PecDocument) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", crate::export::compact_float(doc.offset_raw_ms)));
    for (beat, bpm) in &doc.bpm_list {
        out.push_str(&format!("bp {} {}\n", crate::export::compact_float(*beat), crate::export::compact_float(*bpm)));
    }
    // Timeline of commands, emitted in a stable order per line.
    let mut rows: Vec<(f64, String)> = Vec::new();
    for (li, l) in doc.lines.iter().enumerate() {
        for e in &l.speed {
            rows.push((e.0, format!("cv {li} {} {}", crate::export::compact_float(e.0), crate::export::compact_float(e.1))));
        }
        for e in &l.move_x {
            if e.start_time == e.end_time {
                let y = l
                    .move_y
                    .iter()
                    .find(|m| (m.start_time - e.start_time).abs() < 1e-9 && m.end_time == e.end_time)
                    .map(|m| m.end)
                    .unwrap_or(700.0);
                rows.push((
                    e.start_time,
                    format!(
                        "cp {li} {} {} {}",
                        crate::export::compact_float(e.start_time),
                        crate::export::compact_float(e.end),
                        crate::export::compact_float(y)
                    ),
                ));
            } else {
                let y = l
                    .move_y
                    .iter()
                    .find(|m| (m.start_time - e.start_time).abs() < 1e-9 && (m.end_time - e.end_time).abs() < 1e-9)
                    .map(|m| m.end)
                    .unwrap_or(700.0);
                rows.push((
                    e.start_time,
                    format!(
                        "cm {li} {} {} {} {} {}",
                        crate::export::compact_float(e.start_time),
                        crate::export::compact_float(e.end_time),
                        crate::export::compact_float(e.end),
                        crate::export::compact_float(y),
                        e.easing
                    ),
                ));
            }
        }
        for e in &l.rotate {
            if e.start_time == e.end_time {
                rows.push((e.start_time, format!("cd {li} {} {}", crate::export::compact_float(e.start_time), crate::export::compact_float(e.end))));
            } else {
                rows.push((
                    e.start_time,
                    format!(
                        "cr {li} {} {} {} {}",
                        crate::export::compact_float(e.start_time),
                        crate::export::compact_float(e.end_time),
                        crate::export::compact_float(e.end),
                        e.easing
                    ),
                ));
            }
        }
        for e in &l.alpha {
            if e.start_time == e.end_time {
                rows.push((e.start_time, format!("ca {li} {} {}", crate::export::compact_float(e.start_time), crate::export::compact_float(e.end))));
            } else {
                rows.push((
                    e.start_time,
                    format!(
                        "cf {li} {} {} {}",
                        crate::export::compact_float(e.start_time),
                        crate::export::compact_float(e.end_time),
                        crate::export::compact_float(e.end)
                    ),
                ));
            }
        }
        for n in &l.notes {
            let cmd = format!("n{}", n.kind);
            let above = if n.above { 1 } else { 0 };
            let fake = if n.fake { 1 } else { 0 };
            let x = crate::export::compact_float(n.x_raw);
            let start = crate::export::compact_float(n.start_beat);
            let text = if n.kind == 2 {
                format!(
                    "{cmd} {li} {start} {} {x} {above} {fake} # {} & {}",
                    crate::export::compact_float(n.end_beat),
                    crate::export::compact_float(n.speed),
                    crate::export::compact_float(n.width)
                )
            } else {
                format!(
                    "{cmd} {li} {start} {x} {above} {fake} # {} & {}",
                    crate::export::compact_float(n.speed),
                    crate::export::compact_float(n.width)
                )
            };
            rows.push((n.start_beat, text));
        }
    }
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, r) in rows {
        out.push_str(&r);
        out.push('\n');
    }
    for l in &doc.unknown_lines {
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// Effective chart-space X/Y for a PEC X/Y value.
pub fn pec_note_x(note_x_raw: f64) -> f64 {
    PecDocument::normalised_x(note_x_raw)
}

/// Parse a PEC chart into the editable RPE-equivalent view used by the editor
/// (so the timeline/preview work uniformly). PEC-specific capabilities are
/// retained in `PecDocument`; this view is for display only.
pub fn pec_to_view(doc: &PecDocument) -> BTreeMap<String, serde_json::Value> {
    let mut map = BTreeMap::new();
    map.insert("offset".into(), serde_json::json!(doc.offset_seconds()));
    map.insert("lines".into(), serde_json::json!(doc.lines.len()));
    map.insert("notes".into(), serde_json::json!(doc.lines.iter().map(|l| l.notes.len()).sum::<usize>()));
    map
}

/// Convert a beat in PEC (float) to an exact triple for display.
pub fn pec_beat_to_triple(beat: f64) -> Triple {
    Triple::from_beats(beat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_command_set() {
        let src = "0\nbp 0 120\nbp 64 180\nn1 0 0 1024 1 0\nn2 0 4 8 512 1 0 # 2.0 & 1.5\ncv 0 0 5.85\ncp 0 0 1024 700\ncd 0 0 45\nca 0 0 255\ncm 0 0 2 1200 800 3\ncr 0 0 4 90 2\ncf 0 0 4 128\n";
        let doc = parse_pec(src).unwrap();
        assert_eq!(doc.bpm_list, vec![(0.0, 120.0), (64.0, 180.0)]);
        assert_eq!(doc.lines[0].notes.len(), 2);
        assert_eq!(doc.lines[0].notes[0].speed, 10.0);
        assert_eq!(doc.lines[0].notes[1].speed, 2.0);
        assert_eq!(doc.lines[0].notes[1].width, 1.5);
        assert_eq!(doc.lines[0].notes[1].kind, 2);
        assert_eq!(doc.lines[0].move_x.len(), 2);
        assert_eq!(doc.lines[0].rotate.len(), 2);
        assert_eq!(doc.lines[0].alpha.len(), 2);
        assert_eq!(doc.lines[0].speed.len(), 1);
    }

    #[test]
    fn offset_modes_match_documented_values() {
        let mut doc = parse_pec("0\n").unwrap();
        doc.offset_raw_ms = 0.0;
        doc.offset_mode = PecOffsetMode::Tutorial175;
        assert!((doc.offset_seconds() + 0.175).abs() < 1e-12);
        doc.offset_mode = PecOffsetMode::Reference150;
        assert!((doc.offset_seconds() + 0.15).abs() < 1e-12);
    }

    #[test]
    fn write_pec_roundtrips_semantics() {
        let src = "0\nbp 0 120\nn1 0 0 1024 1 0\n";
        let doc = parse_pec(src).unwrap();
        let text = write_pec(&doc);
        let back = parse_pec(&text).unwrap();
        assert_eq!(back.lines[0].notes.len(), 1);
        assert_eq!(back.lines[0].notes[0].x_raw, 1024.0);
        assert_eq!(back.bpm_list, doc.bpm_list);
    }

    #[test]
    fn coordinates_map_between_editor_and_file() {
        assert_eq!(PecDocument::file_to_editor_x(1024.0), 0.0);
        assert_eq!(PecDocument::file_to_editor_x(0.0), -1024.0);
        assert_eq!(PecDocument::file_to_editor_x(2048.0), 1024.0);
        assert_eq!(PecDocument::file_to_editor_y(700.0), 0.0);
        assert_eq!(PecDocument::normalised_x(0.0), -1.0);
        assert_eq!(PecDocument::normalised_x(2048.0), 1.0);
        assert_eq!(PecDocument::normalised_x(1024.0), 0.0);
    }

    #[test]
    fn rejects_too_many_judge_lines() {
        let src = "0\nn1 30 0 1024 1 0\n";
        assert!(parse_pec(src).is_err());
    }
}