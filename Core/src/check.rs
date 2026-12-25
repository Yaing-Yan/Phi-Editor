//! Format and compatibility diagnostics.
//!
//! Three severities are produced. A check never turns an intentional special
//! effect (negative speed, off-screen block area, negative alpha in RPE) into
//! an error; those are warnings or informational.

use crate::model::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub location: Option<String>,
}

impl Finding {
    pub fn error(code: &str, message: impl Into<String>, location: impl Into<String>) -> Finding {
        Finding { severity: Severity::Error, code: code.into(), message: message.into(), location: Some(location.into()) }
    }
    pub fn warning(code: &str, message: impl Into<String>, location: impl Into<String>) -> Finding {
        Finding { severity: Severity::Warning, code: code.into(), message: message.into(), location: Some(location.into()) }
    }
    pub fn info(code: &str, message: impl Into<String>, location: impl Into<String>) -> Finding {
        Finding { severity: Severity::Info, code: code.into(), message: message.into(), location: Some(location.into()) }
    }
}

/// Run all checks and return the findings.
pub fn check(doc: &ChartDocument) -> Vec<Finding> {
    let mut out = Vec::new();
    match doc.format {
        ChartFormat::Rpe => check_rpe(doc.rpe.as_ref().unwrap_or(&RpeChart::default()), &mut out),
        ChartFormat::Phigros => check_official(doc.official.as_ref().unwrap_or(&OfficialChart::default()), &mut out),
        ChartFormat::Pec => check_pec(doc.pec.as_ref(), &mut out),
    }
    check_common(doc, &mut out);
    out
}

fn check_common(doc: &ChartDocument, out: &mut Vec<Finding>) {
    if doc.info.aspect_ratio <= 0.0 {
        out.push(Finding::error("bad-aspect-ratio", "aspectRatio must be positive", "info.yml:aspectRatio"));
    }
    if doc.info.difficulty < 0.0 {
        out.push(Finding::error("bad-difficulty", "difficulty must be non-negative", "info.yml:difficulty"));
    }
    if doc.info.background_dim < 0.0 || doc.info.background_dim > 1.0 {
        out.push(Finding::warning("bad-background-dim", "backgroundDim should be in [0,1]", "info.yml:backgroundDim"));
    }
    if doc.info.preview_start < 0.0 {
        out.push(Finding::error("bad-preview-start", "previewStart must be non-negative", "info.yml:previewStart"));
    }
    if let Some(pe) = doc.info.preview_end {
        if pe < doc.info.preview_start {
            out.push(Finding::error("bad-preview-end", "previewEnd is before previewStart", "info.yml:previewEnd"));
        }
    }
    if doc.extra.is_some() && doc.info.format.is_none() {
        out.push(Finding::info("extra-without-format", "extra.json present but info.format is unset", "extra.json"));
    }
}

fn check_rpe(chart: &RpeChart, out: &mut Vec<Finding>) {
    // BPM list
    for (i, b) in chart.bpm_list.iter().enumerate() {
        if !b.bpm.is_finite() || b.bpm <= 0.0 {
            out.push(Finding::error("bad-bpm", format!("BPMList[{i}] BPM must be positive"), format!("BPMList[{i}]")));
        }
        let beats = b.start_time.beats();
        if !beats.is_finite() || beats < 0.0 {
            out.push(Finding::error("bad-bpm-time", format!("BPMList[{i}] startTime must be a non-negative beat"), format!("BPMList[{i}]")));
        }
    }
    // Judge lines and father references
    let n = chart.judge_line_list.len();
    for (li, line) in chart.judge_line_list.iter().enumerate() {
        if let Some(father) = line.father {
            // -1 means "no father" and is the standard sentinel in RPE data.
            if father != -1 && (father < -1 || father as usize >= n) {
                out.push(Finding::error("bad-father", format!("judge line {li} references out-of-range father {father}"), format!("judgeLineList[{li}]")));
            }
        }
        if line.bpmfactor <= 0.0 {
            out.push(Finding::error("bad-bpmfactor", format!("judge line {li} bpmfactor must be positive"), format!("judgeLineList[{li}]")));
        }
        // Event layers
        for (li2, layer) in line.event_layers.iter().flatten().enumerate() {
            check_rpe_layer(li, li2, layer, out);
        }
        if let Some(ext) = &line.extended {
            for (name, evs) in [
                ("scaleXEvents", ext.scale_x_events.as_ref()),
                ("scaleYEvents", ext.scale_y_events.as_ref()),
                ("inclineEvents", ext.incline_events.as_ref()),
                ("paintEvents", ext.paint_events.as_ref()),
                ("gifEvents", ext.gif_events.as_ref()),
            ] {
                if let Some(es) = evs {
                    check_rpe_event_times(li, name, es, out);
                }
            }
            if let Some(es) = ext.text_events.as_ref() {
                for (ei, e) in es.iter().enumerate() {
                    let st = e.start_time.beats();
                    let en = e.end_time.beats();
                    if !st.is_finite() || !en.is_finite() || en < st {
                        out.push(Finding::error("bad-event-range", format!("textEvents[{ei}] has an invalid time range"), format!("judgeLineList[{li}].textEvents[{ei}]")));
                    }
                }
            }
        }
        // Notes
        if let Some(notes) = &line.notes {
            let mut seen: HashSet<(u64, u64)> = HashSet::new();
            for (ni, note) in notes.iter().enumerate() {
                if note.kind == 0 || note.kind > 4 {
                    out.push(Finding::error("bad-note-type", format!("note {ni} has unknown type {}", note.kind), format!("judgeLineList[{li}].notes[{ni}]")));
                }
                if note.start_time.beats() > note.end_time.beats() && note.kind == 2 {
                    out.push(Finding::error("bad-hold", format!("note {ni} Hold ends before it starts"), format!("judgeLineList[{li}].notes[{ni}]")));
                }
                if !(0..=255).contains(&note.alpha) {
                    out.push(Finding::warning("bad-alpha", format!("note {ni} alpha {} outside 0..255", note.alpha), format!("judgeLineList[{li}].notes[{ni}]")));
                }
                if note.judge_area <= 0.0 {
                    out.push(Finding::warning("bad-judge-area", format!("note {ni} judgeArea must be positive"), format!("judgeLineList[{li}].notes[{ni}]")));
                }
                let key = (note.start_time.beats().to_bits(), note.position_x.to_bits());
                if !seen.insert(key) {
                    out.push(Finding::warning("duplicate-note", format!("note {ni} duplicates another at the same time and X"), format!("judgeLineList[{li}].notes[{ni}]")));
                }
            }
        }
        if let Some(num) = line.num_of_notes {
            let actual = line.notes.as_ref().map(|n| n.len()).unwrap_or(0);
            if num != actual as i64 {
                out.push(Finding::info("num-of-notes-mismatch", format!("judge line {li} numOfNotes {num} differs from stored {actual} notes"), format!("judgeLineList[{li}]")));
            }
        }
    }
    // Cyclic father references.
    for i in 0..n {
        let mut cur = i;
        for _ in 0..n {
            let father = chart.judge_line_list[cur].father.unwrap_or(-1);
            if father < 0 {
                break;
            }
            if father as usize == i {
                out.push(Finding::error("father-cycle", format!("judge line {i} is part of a father cycle"), format!("judgeLineList[{i}]")));
                break;
            }
            cur = father as usize;
            if cur == i {
                out.push(Finding::error("father-cycle", format!("judge line {i} is part of a father cycle"), format!("judgeLineList[{i}]")));
                break;
            }
        }
    }
}

fn check_rpe_layer(line: usize, layer: usize, l: &RpeEventLayer, out: &mut Vec<Finding>) {
    for (name, evs) in [
        ("alphaEvents", l.alpha_events.as_ref()),
        ("moveXEvents", l.move_x_events.as_ref()),
        ("moveYEvents", l.move_y_events.as_ref()),
        ("rotateEvents", l.rotate_events.as_ref()),
    ] {
        if let Some(es) = evs {
            check_rpe_event_times(line, &format!("{name}"), es, out);
        }
    }
}

fn check_rpe_event_times(line: usize, name: &str, es: &[RpeEvent], out: &mut Vec<Finding>) {
    for (i, e) in es.iter().enumerate() {
        let st = e.start_time.beats();
        let en = e.end_time.beats();
        if !st.is_finite() || !en.is_finite() {
            out.push(Finding::error("bad-event-time", format!("{name}[{i}] has a non-finite time"), format!("judgeLineList[{line}].{name}[{i}]")));
        } else if en < st {
            out.push(Finding::error("bad-event-range", format!("{name}[{i}] ends before it starts"), format!("judgeLineList[{line}].{name}[{i}]")));
        }
        // The reference runtime falls back to linear for factors outside 1..=29
        // (0 is treated like 1). Warn only when a real value is out of range.
        if e.easing_type < 0 || e.easing_type > 29 {
            out.push(Finding::warning("easing-fallback", format!("{name}[{i}] easingType {} is outside 1..29; the reference runtime falls back to Linear", e.easing_type), format!("judgeLineList[{line}].{name}[{i}]")));
        }
        if e.bezier != 0 && e.bezier_points.iter().any(|p| !p.is_finite()) {
            out.push(Finding::error("bad-bezier", format!("{name}[{i}] has non-finite bezier points"), format!("judgeLineList[{line}].{name}[{i}]")));
        }
    }
}

fn check_official(chart: &OfficialChart, out: &mut Vec<Finding>) {
    if !(1..=3).contains(&chart.format_version) {
        out.push(Finding::warning("bad-format-version", format!("formatVersion {} is outside the known 1..3 range", chart.format_version), "formatVersion"));
    }
    for (li, line) in chart.judge_line_list.iter().enumerate() {
        if !line.bpm.is_finite() || line.bpm <= 0.0 {
            out.push(Finding::error("bad-bpm", format!("judge line {li} BPM must be positive"), format!("judgeLineList[{li}]")));
        }
        for (name, evs) in [
            ("judgeLineMoveEvents", line.move_events.as_slice()),
            ("judgeLineRotateEvents", line.rotate_events.as_slice()),
            ("judgeLineDisappearEvents", line.disappear_events.as_slice()),
        ] {
            for (ei, e) in evs.iter().enumerate() {
                if e.end_time < e.start_time {
                    out.push(Finding::error("bad-event-range", format!("{name}[{ei}] ends before it starts"), format!("judgeLineList[{li}].{name}[{ei}]")));
                }
            }
        }
        for (ni, n) in line.notes_above.iter().chain(line.notes_below.iter()).enumerate() {
            if n.kind == 0 || n.kind > 4 {
                out.push(Finding::error("bad-note-type", format!("note {ni} has unknown type {n}", n = n.kind), format!("judgeLineList[{li}].notes[{ni}]")));
            }
            if n.kind == 3 && n.hold_time <= 0.0 {
                out.push(Finding::error("bad-hold", format!("note {ni} Hold has non-positive holdTime"), format!("judgeLineList[{li}].notes[{ni}]")));
            }
            if !n.time.is_finite() || n.time < 0.0 {
                out.push(Finding::error("bad-note-time", format!("note {ni} has invalid time"), format!("judgeLineList[{li}].notes[{ni}]")));
            }
        }
    }
    for (bi, b) in chart.block_area_list.iter().enumerate() {
        if b.disappear_time < b.appear_time {
            out.push(Finding::error("bad-block-lifetime", format!("block area {bi} disappears before it appears"), format!("blockAreaList[{bi}]")));
        }
        if b.disable_time < b.enable_time {
            out.push(Finding::warning("bad-block-enable", format!("block area {bi} disables before it enables"), format!("blockAreaList[{bi}]")));
        }
        for (ri, e) in b.rotate_events.iter().enumerate() {
            if !(0..=14).contains(&e.ease_type) {
                out.push(Finding::warning("bad-block-easing", format!("block area {bi} rotateEvents[{ri}] easeType outside 0..14"), format!("blockAreaList[{bi}].rotateEvents[{ri}]")));
            }
        }
    }
}

fn check_pec(pec: Option<&PecChart>, out: &mut Vec<Finding>) {
    let Some(pec) = pec else { return };
    let mut lines = pec.lines.iter().filter(|l| !l.trim().is_empty());
    if lines.next().is_none() {
        out.push(Finding::error("empty-pec", "PEC chart has no offset line", "line 1"));
    }
    let line_count: usize = pec
        .lines
        .iter()
        .filter(|l| l.trim_start().starts_with('n'))
        .map(|l| l.split_whitespace().nth(1).and_then(|s| s.parse::<usize>().ok()).unwrap_or(0))
        .max()
        .unwrap_or(0);
    if line_count > 30 {
        out.push(Finding::warning("too-many-lines", format!("PEC declares {line_count} judge lines; the original editor supports at most 30"), "PEC"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_bad_father_and_bad_bpm() {
        let doc = ChartDocument::new_rpe();
        let mut rpe = doc.rpe.clone().unwrap();
        rpe.judge_line_list[0].father = Some(5);
        rpe.bpm_list[0].bpm = -10.0;
        let doc = ChartDocument { rpe: Some(rpe), ..doc };
        let findings = check(&doc);
        let codes: Vec<&str> = findings.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"bad-father"));
        assert!(codes.contains(&"bad-bpm"));
    }

    #[test]
    fn official_reports_bad_note_type() {
        let mut doc = ChartDocument::new_official();
        doc.official.as_mut().unwrap().judge_line_list[0].notes_above.push(OfficialNote {
            kind: 9,
            ..Default::default()
        });
        let findings = check(&doc);
        assert!(findings.iter().any(|f| f.code == "bad-note-type"));
    }
}
