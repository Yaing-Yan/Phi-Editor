//! Render-ready runtime snapshot.
//!
//! This is the single shared evaluation used by the editor preview, the
//! timeline, full-screen play, AutoPlay, immersive recording and the
//! compatibility checker. A given (chart, time, aspect) always resolves to the
//! same snapshot.
//!
//! Coordinates are **chart space**: `x` and `y` are in `-1..1` where the screen
//! is `W × H`, `aspect = W / H`, and
//! `screen_x = (x + 1) / 2 * W`, `screen_y = (1 - (y * aspect + 1) / 2) * H`.
//! The aspect factor is applied by the renderer so a snapshot stays valid while
//! the window is resized.

use crate::math::{Mat3, Vec2};
use crate::model::*;
use crate::parse::{official_seconds_per_tick, rpe_bpm_list, rpe_line_bpm_list};
use crate::pec::{parse_pec, PecDocument};
use crate::runtime::{
    official_speed_height, rpe_alpha, rpe_move_x, rpe_move_y, rpe_note_x, rpe_rotation, rpe_speed_height,
    BlockPhase, HEIGHT_RATIO, OFFICIAL_NOTE_X_SCALE, RPE_HEIGHT, RPE_WIDTH,
};
use crate::time::BpmList;
use crate::tween::{rpe_easing_fn, RPE_TWEEN_MAP, TWEEN_FUNCTIONS};
use serde::Serialize;

/// Chart-space unit for RPE x: `position_x / (1350 / 2)`.
pub const RPE_NOTE_X_DIV: f64 = RPE_WIDTH / 2.0;
/// Official note X: `position_x * 2 * 9 / 160`.
pub const OFFICIAL_NOTE_X: f64 = OFFICIAL_NOTE_X_SCALE;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub time: f64,
    pub aspect: f64,
    pub beat: f64,
    pub bpm: f64,
    pub lines: Vec<LineSnapshot>,
    pub notes: Vec<NoteSnapshot>,
    pub blocks: Vec<BlockSnapshot>,
    pub effects: Vec<EffectSnapshot>,
    pub videos: Vec<VideoSnapshot>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineSnapshot {
    pub index: usize,
    pub name: String,
    pub parent: Option<usize>,
    /// Chart-space position of the line origin.
    pub x: f64,
    pub y: f64,
    /// Degrees, counter-clockwise.
    pub rotation: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub alpha: f64,
    pub texture: String,
    pub is_gif: bool,
    /// Progress (0..1) of the line's GIF texture from gifEvents.
    pub gif: f64,
    pub text: String,
    pub is_text: bool,
    pub attach_ui: Option<String>,
    pub color: [f64; 3],
    pub cover: bool,
    pub z_order: i64,
    pub visible: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSnapshot {
    pub line: usize,
    pub index: usize,
    pub kind: String,
    pub time: f64,
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    pub alpha: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub tint: [f64; 3],
    pub above: bool,
    pub fake: bool,
    pub is_hold: bool,
    pub hold_end_time: f64,
    pub hold_end_x: f64,
    pub hold_end_y: f64,
    pub texture: String,
    pub visible: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockSnapshot {
    pub index: usize,
    /// Chart-space center and half-size.
    pub x: f64,
    pub y: f64,
    pub half_x: f64,
    pub half_y: f64,
    pub rotation: f64,
    pub alpha: f64,
    pub active: bool,
    pub ready: bool,
    pub subtract: bool,
    pub visible: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectSnapshot {
    pub index: usize,
    pub name: String,
    pub global: bool,
    pub start: f64,
    pub end: f64,
    pub progress: f64,
    pub active: bool,
    pub uniforms: Vec<UniformSnapshot>,
}

/// A resolved shader parameter. `values` holds 1, 2 or 4 components.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UniformSnapshot {
    pub name: String,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSnapshot {
    pub index: usize,
    pub path: String,
    pub scale: String,
    pub start: f64,
    pub alpha: f64,
    pub dim: f64,
    pub active: bool,
}

/// Resolve a document at `time` for the given `aspect`.
pub fn snapshot(doc: &ChartDocument, time: f64, aspect: f64) -> Snapshot {
    snapshot_windowed(doc, time, aspect, None)
}

/// Resolve a document at `time`, optionally keeping only notes whose time
/// range intersects `window` (`[from, to]` seconds). The editor passes a window
/// around the playhead so a 4000-note chart does not serialise every note for
/// every frame.
pub fn snapshot_windowed(doc: &ChartDocument, time: f64, aspect: f64, window: Option<(f64, f64)>) -> Snapshot {
    let mut snap = match doc.format {
        ChartFormat::Rpe => snapshot_rpe(doc, time, aspect),
        ChartFormat::Phigros => snapshot_official(doc, time, aspect),
        ChartFormat::Pec => snapshot_pec(doc, time, aspect),
    };
    if let Some((from, to)) = window {
        snap.notes.retain(|n| {
            let start = n.time;
            let end = if n.is_hold { n.hold_end_time.max(start) } else { start };
            end >= from && start <= to
        });
    }
    snap
}

fn empty_snapshot(time: f64, aspect: f64, bpm: &BpmList) -> Snapshot {
    Snapshot {
        time,
        aspect,
        beat: bpm.beat(time),
        bpm: bpm.now_bpm(time),
        lines: Vec::new(),
        notes: Vec::new(),
        blocks: Vec::new(),
        effects: Vec::new(),
        videos: Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// RPE
// ---------------------------------------------------------------------------

fn ext_scale(ext: &Option<RpeExtendedEvents>, which: bool, bpm: &BpmList, t: f64) -> f64 {
    // Additive across layers for the scale events, default 1.
    let Some(ext) = ext else { return 1.0 };
    let events = if which { ext.scale_x_events.as_ref() } else { ext.scale_y_events.as_ref() };
    let Some(events) = events else { return 1.0 };
    if events.is_empty() {
        return 1.0;
    }
    let mut total = 0.0;
    let mut seen = false;
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        let en = bpm.time_beats(e.end_time.beats());
        if t < st {
            // Before the first event the reference uses the first start value.
            total += e.start;
            seen = true;
            continue;
        }
        if t >= en {
            total += e.end;
            seen = true;
        } else {
            let p = (t - st) / (en - st).max(1e-12);
            let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
            let curve = TWEEN_FUNCTIONS[raw as usize](p);
            total += e.start + curve * (e.end - e.start);
            seen = true;
        }
    }
    if seen {
        total
    } else {
        1.0
    }
}

/// Incline angle in degrees at `t` (default 0). The reference reads the
/// covering event and holds the nearest value otherwise.
fn ext_incline(ext: &Option<RpeExtendedEvents>, bpm: &BpmList, t: f64) -> f64 {
    let Some(ext) = ext else { return 0.0 };
    let Some(events) = ext.incline_events.as_ref() else { return 0.0 };
    if events.is_empty() {
        return 0.0;
    }
    let mut value = 0.0;
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        let en = bpm.time_beats(e.end_time.beats());
        if t < st {
            break;
        }
        if t <= en {
            let p = if en > st { (t - st) / (en - st) } else { 1.0 };
            let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
            let curve = TWEEN_FUNCTIONS[raw as usize](p.clamp(0.0, 1.0));
            return e.start + curve * (e.end - e.start);
        }
        value = e.end;
    }
    value
}

/// GIF progress in 0..1 at `t` (default 0), from gifEvents.
fn ext_progress(ext: &Option<RpeExtendedEvents>, bpm: &BpmList, t: f64) -> f64 {
    let Some(ext) = ext else { return 0.0 };
    let Some(events) = ext.gif_events.as_ref() else { return 0.0 };
    let mut value = 0.0;
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        let en = bpm.time_beats(e.end_time.beats());
        if t < st {
            break;
        }
        if t <= en {
            let p = if en > st { (t - st) / (en - st) } else { 1.0 };
            let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
            let curve = TWEEN_FUNCTIONS[raw as usize](p.clamp(0.0, 1.0));
            return (e.start + curve * (e.end - e.start)).clamp(0.0, 1.0);
        }
        value = e.end;
    }
    value.clamp(0.0, 1.0)
}

fn ext_text(ext: &Option<RpeExtendedEvents>, bpm: &BpmList, t: f64) -> (String, bool) {
    let Some(ext) = ext else { return (String::new(), false) };
    let Some(events) = ext.text_events.as_ref() else { return (String::new(), false) };
    if events.is_empty() {
        return (String::new(), false);
    }
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        let en = bpm.time_beats(e.end_time.beats());
        if t < st || t > en {
            continue;
        }
        let p = if en > st { (t - st) / (en - st) } else { 1.0 };
        let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
        let curve = TWEEN_FUNCTIONS[raw as usize](p.clamp(0.0, 1.0));
        // The reference interpolates by character count when both strings
        // share a prefix, otherwise snaps to `start` (or the `%P%` fallback).
        if e.start.chars().zip(e.end.chars()).all(|(a, b)| a == b) {
            let x: Vec<char> = e.start.chars().collect();
            let y: Vec<char> = e.end.chars().collect();
            if x.len() <= y.len() {
                let n = ((y.len() - x.len()) as f64 * curve).round() as usize + x.len();
                let text: String = x.iter().chain(y[x.len()..n.min(y.len())].iter()).collect();
                return (text, true);
            }
        }
        if e.start.contains("%P%") {
            return (e.start.replace("%P%", ""), true);
        }
        return (e.start.clone(), true);
    }
    (String::new(), false)
}

fn ext_color(ext: &Option<RpeExtendedEvents>, bpm: &BpmList, t: f64) -> [f64; 3] {
    let Some(ext) = ext else { return [1.0, 1.0, 1.0] };
    let Some(events) = ext.color_events.as_ref() else { return [1.0, 1.0, 1.0] };
    if events.is_empty() {
        return [1.0, 1.0, 1.0];
    }
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        let en = bpm.time_beats(e.end_time.beats());
        if t < st || t > en {
            continue;
        }
        let p = if en > st { (t - st) / (en - st) } else { 1.0 };
        let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
        let curve = TWEEN_FUNCTIONS[raw as usize](p.clamp(0.0, 1.0));
        let lerp = |a: u8, b: u8| a as f64 / 255.0 + curve * (b as f64 / 255.0 - a as f64 / 255.0);
        return [lerp(e.start[0], e.end[0]), lerp(e.start[1], e.end[1]), lerp(e.start[2], e.end[2])];
    }
    // Between events, hold the nearest value like the reference.
    let mut value = [1.0, 1.0, 1.0];
    for e in events {
        let st = bpm.time_beats(e.start_time.beats());
        if t >= st {
            value = [e.end[0] as f64 / 255.0, e.end[1] as f64 / 255.0, e.end[2] as f64 / 255.0];
        }
    }
    value
}

/// RPE control curve lookup by field name (`alpha`, `size`, `pos`, `y`, `skew`).
fn ctrl_value(events: &[RpeCtrlEvent], key: &str, distance: f64) -> Option<f64> {
    if events.is_empty() {
        return None;
    }
    let mut kfs: Vec<(f64, f64, u8)> = events
        .iter()
        .filter_map(|e| {
            let v = e.value.get(key).copied()?;
            Some((e.x, v, e.easing.clamp(1, 29)))
        })
        .collect();
    if kfs.is_empty() {
        return None;
    }
    kfs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let idx = kfs.partition_point(|k| k.0 <= distance).saturating_sub(1);
    if idx + 1 >= kfs.len() {
        return Some(kfs[idx].1);
    }
    let (x0, v0, e0) = kfs[idx];
    let (x1, v1, _) = kfs[idx + 1];
    let p = ((distance - x0) / (x1 - x0).max(1e-12)).clamp(0.0, 1.0);
    let curve = rpe_easing_fn(e0 as i64)(p);
    Some(v0 + curve * (v1 - v0))
}

fn rpe_note_alpha(note: &RpeNote, bpm: &BpmList, t: f64) -> f64 {
    // `visibleTime` is a lead time (seconds before the note becomes visible);
    // 999999 means always visible.
    let note_time = bpm.time_beats(note.start_time.beats());
    let a = (note.alpha as f64 / 255.0).min(1.0);
    let visible = note.visible_time >= 999_999.0 || t >= note_time - note.visible_time;
    if visible {
        a
    } else {
        0.0
    }
}

fn snapshot_rpe(doc: &ChartDocument, time: f64, aspect: f64) -> Snapshot {
    let Some(chart) = &doc.rpe else { return empty_snapshot(time, aspect, &BpmList::new(vec![(0.0, 120.0)])) };
    let bpm = rpe_bpm_list(chart);
    let mut snap = empty_snapshot(time, aspect, &bpm);
    let line_count = chart.judge_line_list.len();
    let line_bpms: Vec<BpmList> = chart.judge_line_list.iter().map(|l| rpe_line_bpm_list(chart, l)).collect();

    // World matrices with memoised parent resolution.
    let mut worlds: Vec<Option<Mat3>> = vec![None; line_count];
    fn world_of(
        i: usize,
        lines: &[RpeJudgeLine],
        bpms: &[BpmList],
        t: f64,
        worlds: &mut Vec<Option<Mat3>>,
        depth: usize,
    ) -> Mat3 {
        if let Some(m) = worlds[i] {
            return m;
        }
        let line = &lines[i];
        let b = &bpms[i];
        let tx = rpe_move_x(&line.event_layers, b, t);
        let ty = rpe_move_y(&line.event_layers, b, t);
        let rot = rpe_rotation(&line.event_layers, b, t);
        let sx = ext_scale(&line.extended, true, b, t);
        let sy = ext_scale(&line.extended, false, b, t);
        let local = Mat3::translation(Vec2::new(tx, ty))
            .mul(Mat3::rotation(rot.to_radians()))
            .mul(Mat3::scale(sx, sy));
        let parent = match line.father {
            Some(p) if p >= 0 && (p as usize) < lines.len() && (p as usize) != i && depth < 64 => {
                Some(world_of(p as usize, lines, bpms, t, worlds, depth + 1))
            }
            _ => None,
        };
        let m = match parent {
            Some(pm) => pm.mul(local),
            None => local,
        };
        worlds[i] = Some(m);
        m
    }

    for (i, line) in chart.judge_line_list.iter().enumerate() {
        let b = &line_bpms[i];
        let m = world_of(i, &chart.judge_line_list, &line_bpms, time, &mut worlds, 0);
        let pos = m.transform_point(Vec2::ZERO);
        let rot_deg = m.m[3].atan2(m.m[0]).to_degrees();
        let (sx, sy) = (m.m[0].hypot(m.m[3]), m.m[1].hypot(m.m[4]));
        let alpha = rpe_alpha(&line.event_layers, b, time).clamp(0.0, 1.0);
        let (text, is_text) = ext_text(&line.extended, b, time);
        let is_gif = line.is_gif;
        let attach = line.attach_ui.clone().filter(|s| !s.is_empty());
        let visible = alpha > 0.0 && attach.is_none() && !(is_text && text.is_empty());

        snap.lines.push(LineSnapshot {
            index: i,
            name: line.name.clone(),
            parent: line.father.filter(|p| *p >= 0).map(|p| p as usize),
            x: pos.x,
            y: pos.y,
            rotation: rot_deg,
            scale_x: sx,
            scale_y: sy,
            alpha,
            texture: line.texture.clone(),
            is_gif,
            gif: ext_progress(&line.extended, b, time),
            text,
            is_text,
            attach_ui: attach,
            color: ext_color(&line.extended, b, time),
            cover: line.is_cover != 0,
            z_order: line.z_order,
            visible,
        });

        let Some(notes) = &line.notes else { continue };
        let line_floor = rpe_speed_height(&line.event_layers, b, time);
        for (ni, note) in notes.iter().enumerate() {
            let note_time = b.time_beats(note.start_time.beats());
            let y_off_engine = note.y_offset * 2.0 / RPE_HEIGHT * note.speed;
            let floor_at_note = rpe_speed_height(&line.event_layers, b, note_time);
            let distance = (floor_at_note - line_floor) * note.speed + y_off_engine;
            let mut x = rpe_note_x(note);
            let mut alpha = rpe_note_alpha(note, b, time) * alpha;
            let mut scale_x = note.size;
            let is_hold = note.kind == 2;

            // Controls: the independent variable is the distance between the
            // note and the line, in RPE units.
            let ctrl_distance = (floor_at_note - line_floor + y_off_engine) * RPE_HEIGHT / 2.0;
            if let Some(v) = ctrl_value(&line.alpha_control, "alpha", ctrl_distance) {
                alpha *= v;
            }
            if !is_hold {
                if let Some(v) = ctrl_value(&line.size_control, "size", ctrl_distance) {
                    scale_x *= v;
                }
                if let Some(v) = ctrl_value(&line.pos_control, "pos", ctrl_distance) {
                    x *= v;
                }
            }
            let y_scale = if !is_hold {
                ctrl_value(&line.y_control, "y", ctrl_distance).unwrap_or(1.0)
            } else {
                1.0
            };
            let distance = distance * y_scale;

            // Incline (degrees) and the skew control add an angle whose sine
            // narrows X with distance: x *= 1 - sin(a) * (distance + yOffset) * 1.25.
            // The skew control follows ReChigros (the prpr reference has none).
            let incline_deg = ext_incline(&line.extended, b, time)
                + if is_hold {
                    0.0
                } else {
                    ctrl_value(&line.skew_control, "skew", ctrl_distance).unwrap_or(0.0)
                };
            let incline_sin = incline_deg.to_radians().sin();
            if incline_sin.abs() > 1e-12 {
                let incline_val = 1.0 - incline_sin * (distance + y_off_engine) * 1.25;
                x *= incline_val;
            }

            let mut local = Mat3::translation(Vec2::new(x, distance)).mul(Mat3::scale(scale_x, 1.0));
            if note.above != 1 {
                local = local.mul(Mat3::rotation(std::f64::consts::PI));
            }
            let world = m.mul(local);
            let pos = world.transform_point(Vec2::ZERO);
            let rot = world.m[3].atan2(world.m[0]).to_degrees();
            let (wsx, wsy) = (world.m[0].hypot(world.m[3]), world.m[1].hypot(world.m[4]));

            let hold_end_time = if is_hold { b.time_beats(note.end_time.beats()) } else { note_time };
            // The tail must be in world space: the line may be translated or
            // rotated, and the note itself may be flipped for the back side.
            let (hold_end_x, hold_end_y) = if is_hold {
                let end_floor = rpe_speed_height(&line.event_layers, b, hold_end_time);
                let end_distance =
                    ((end_floor - line_floor) * note.speed + y_off_engine) * y_scale;
                let end_world = world.transform_point(Vec2::new(0.0, end_distance - distance));
                (end_world.x, end_world.y)
            } else {
                (pos.x, pos.y)
            };

            let tint = note
                .color
                .or(note.tint)
                .map(|c| [c.r as f64 / 255.0, c.g as f64 / 255.0, c.b as f64 / 255.0])
                .unwrap_or([1.0, 1.0, 1.0]);

            snap.notes.push(NoteSnapshot {
                line: i,
                index: ni,
                kind: match note.kind {
                    1 => "tap",
                    2 => "hold",
                    3 => "flick",
                    4 => "drag",
                    _ => "tap",
                }
                .to_string(),
                time: note_time,
                x: pos.x,
                y: pos.y,
                rotation: rot,
                alpha: alpha.clamp(0.0, 1.0),
                scale_x: wsx,
                scale_y: wsy,
                tint,
                above: note.above == 1,
                fake: note.is_fake != 0,
                is_hold,
                hold_end_time,
                hold_end_x,
                hold_end_y,
                texture: String::new(),
                // alpha already encodes the visibleTime lead window.
                visible: alpha > 0.0,
            });
        }
    }

    // RPE Next noise areas (different model from Official block areas).
    if let Some(blocks) = &chart.block_area_list {
        for (i, b) in blocks.iter().enumerate() {
            snap.blocks.push(rpe_block_snapshot(i, b, &bpm, time, aspect));
        }
    }

    if let Some(extra) = &doc.extra {
        snapshot_extra(&mut snap, extra, time);
    }
    snap
}

fn rpe_block_snapshot(index: usize, b: &RpeBlockArea, bpm: &BpmList, t: f64, aspect: f64) -> BlockSnapshot {
    let appear = bpm.time_beats(b.appear_time.beats());
    let disappear = bpm.time_beats(b.disappear_time.beats());
    // Active intervals are beat triples.
    let intervals: Vec<(f64, f64)> = b
        .active_intervals
        .iter()
        .map(|a| (bpm.time_beats(a.start_time.beats()), bpm.time_beats(a.end_time.beats())))
        .collect();
    let active = intervals.iter().any(|(s, e)| t >= *s && t < *e);
    let visible = t >= appear && t < disappear;
    let alpha = if !visible {
        0.0
    } else if !active && t < appear + 0.5 {
        ((t - appear) / 0.5).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let pct = |x: f64, y: f64| Vec2::new(2.0 * x - 1.0, (2.0 * y - 1.0) / aspect);
    let bl = pct(b.bottom_left.x, b.bottom_left.y);
    let tr = pct(b.top_right.x, b.top_right.y);
    BlockSnapshot {
        index,
        x: (bl.x + tr.x) * 0.5,
        y: (bl.y + tr.y) * 0.5,
        half_x: (tr.x - bl.x).abs() * 0.5,
        half_y: (tr.y - bl.y).abs() * 0.5,
        rotation: 0.0,
        alpha,
        active,
        ready: visible && !active && t < appear + 0.5,
        subtract: b.is_invert,
        visible,
    }
}

// ---------------------------------------------------------------------------
// Official
// ---------------------------------------------------------------------------

/// Official `formatVersion` 1 packs move coordinates as integers:
/// `x = (v - v % 1000) / 1000 / 880`, `y = (v % 1000) / 520`.
/// Rust's `%` keeps the sign, matching the reference's C++ remainder.
fn decode_v1_x(v: f64) -> f64 {
    let p = v.round() as i64;
    ((p - p % 1000) / 1000) as f64 / 880.0
}

fn decode_v1_y(v: f64) -> f64 {
    let p = v.round() as i64;
    (p % 1000) as f64 / 520.0
}

fn snapshot_official(doc: &ChartDocument, time: f64, aspect: f64) -> Snapshot {
    let Some(chart) = &doc.official else { return empty_snapshot(time, aspect, &BpmList::new(vec![(0.0, 120.0)])) };
    let first_bpm = chart.judge_line_list.first().map(|l| l.bpm).unwrap_or(120.0);
    let bpm = BpmList::new(vec![(0.0, first_bpm)]);
    let mut snap = empty_snapshot(time, aspect, &bpm);

    for (i, line) in chart.judge_line_list.iter().enumerate() {
        let r = official_seconds_per_tick(line.bpm);
        // With no events the reference's animation defaults to 0, which for
        // the position maps to the centre and for alpha to fully visible.
        // formatVersion 1 stores packed integers instead of 0..1 floats.
        let v1 = chart.format_version == 1;
        let x = eval_official(line.move_events.as_slice(), r, time, |e| {
            if v1 {
                (decode_v1_x(e.start), decode_v1_x(e.end))
            } else {
                (e.start, e.end)
            }
        })
        .map(|v| -1.0 + 2.0 * v)
        .unwrap_or(0.0);
        let y = eval_official(line.move_events.as_slice(), r, time, |e| {
            if v1 {
                (decode_v1_y(e.start2), decode_v1_y(e.end2))
            } else {
                (e.start2, e.end2)
            }
        })
        .map(|v| -1.0 + 2.0 * v)
        .unwrap_or(0.0)
            / aspect;
        let rot = eval_official(line.rotate_events.as_slice(), r, time, |e| (e.start, e.end)).unwrap_or(0.0);
        let alpha = eval_official(line.disappear_events.as_slice(), r, time, |e| (e.start, e.end)).unwrap_or(1.0).clamp(0.0, 1.0);
        let floor = official_speed_height(&line.speed_events, line.bpm, time);
        let m = Mat3::translation(Vec2::new(x, y)).mul(Mat3::rotation(rot.to_radians()));
        let pos = m.transform_point(Vec2::ZERO);

        snap.lines.push(LineSnapshot {
            index: i,
            name: format!("Line {}", i),
            parent: None,
            x: pos.x,
            y: pos.y,
            rotation: rot,
            scale_x: 1.0,
            scale_y: 1.0,
            alpha,
            texture: "line.png".into(),
            is_gif: false,
            gif: 0.0,
            text: String::new(),
            is_text: false,
            attach_ui: None,
            color: [1.0, 1.0, 1.0],
            cover: true,
            z_order: 0,
            visible: alpha > 0.0,
        });

        for (above, notes) in [(true, &line.notes_above), (false, &line.notes_below)] {
            for (ni, note) in notes.iter().enumerate() {
                let t = note.time * r;
                let speed = if note.kind == 3 { 1.0 } else { note.speed };
                let start_height = official_speed_height(&line.speed_events, line.bpm, t);
                let y_local = (start_height - floor) * speed;
                let local = Mat3::translation(Vec2::new(note.position_x * OFFICIAL_NOTE_X, y_local));
                let local = if above { local } else { local.mul(Mat3::rotation(std::f64::consts::PI)) };
                let world = m.mul(local);
                let pos = world.transform_point(Vec2::ZERO);
                let rot2 = world.m[3].atan2(world.m[0]).to_degrees();
                let is_hold = note.kind == 3;
                let hold_end_time = if is_hold { (note.time + note.hold_time) * r } else { t };
                let hold_length = note.hold_time * note.speed * r / HEIGHT_RATIO;
                let (hold_end_x, hold_end_y) = if is_hold {
                    let end_world = world.transform_point(Vec2::new(0.0, hold_length));
                    (end_world.x, end_world.y)
                } else {
                    (pos.x, pos.y)
                };
                snap.notes.push(NoteSnapshot {
                    line: i,
                    index: ni,
                    kind: match note.kind {
                        1 => "tap",
                        2 => "drag",
                        3 => "hold",
                        4 => "flick",
                        _ => "tap",
                    }
                    .to_string(),
                    time: t,
                    x: pos.x,
                    y: pos.y,
                    rotation: rot2,
                    alpha,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    tint: [1.0, 1.0, 1.0],
                    above,
                    fake: false,
                    is_hold,
                    hold_end_time,
                    hold_end_x,
                    hold_end_y,
                    texture: String::new(),
                    visible: alpha > 0.0,
                });
            }
        }
    }

    for (i, b) in chart.block_area_list.iter().enumerate() {
        let phase = b.phase(time);
        let tr = b.transform(time, aspect);
        let visible = phase != BlockPhase::Hidden;
        let ready = visible && phase != BlockPhase::Active && time < b.enable_time && time >= b.enable_time - 0.5;
        let alpha = if !visible {
            0.0
        } else if phase != BlockPhase::Active && !b.is_active(b.appear_time) {
            ((time - b.appear_time) / 0.5).clamp(0.0, 1.0)
        } else {
            1.0
        };
        snap.blocks.push(BlockSnapshot {
            index: i,
            x: tr.center.x,
            y: tr.center.y,
            half_x: tr.size.x.abs() * 0.5,
            half_y: tr.size.y.abs() * 0.5,
            rotation: tr.rotation,
            alpha,
            active: phase == BlockPhase::Active,
            ready,
            subtract: b.is_subtract,
            visible,
        });
    }

    if let Some(extra) = &doc.extra {
        snapshot_extra(&mut snap, extra, time);
    }
    snap
}

/// Evaluate an Official event track at `t` (seconds).
///
/// Events are keyframes: at `startTime` the value is `start`, at `endTime` it
/// is `end`, linearly interpolated in between. Before the first event and after
/// the last one the nearest authored value is held.
fn eval_official(
    events: &[OfficialEvent],
    r: f64,
    t: f64,
    pair: impl Fn(&OfficialEvent) -> (f64, f64),
) -> Option<f64> {
    if events.is_empty() {
        return None;
    }
    let mut value = pair(&events[0]).0;
    for e in events {
        let st = e.start_time * r;
        let en = e.end_time * r;
        let (a, b) = pair(e);
        if t < st {
            break;
        }
        if t <= en {
            let span = en - st;
            if span <= 1e-12 {
                return Some(b);
            }
            let p = (t - st) / span;
            return Some(a + p * (b - a));
        }
        value = b;
    }
    Some(value)
}

// ---------------------------------------------------------------------------
// PEC
// ---------------------------------------------------------------------------

fn snapshot_pec(doc: &ChartDocument, time: f64, aspect: f64) -> Snapshot {
    let Some(pec) = &doc.pec else { return empty_snapshot(time, aspect, &BpmList::new(vec![(0.0, 120.0)])) };
    let source = pec.lines.join("\n");
    let Ok(parsed) = parse_pec(&source) else { return empty_snapshot(time, aspect, &BpmList::new(vec![(0.0, 120.0)])) };
    let bpm = BpmList::new(parsed.bpm_list.clone());
    let mut snap = empty_snapshot(time, aspect, &bpm);

    // PEC speed events are instantaneous multipliers of 1/5.85 units.
    let pec_floor = |line: &crate::pec::PecJudgeLine, t: f64| -> f64 {
        let mut h = 0.0;
        let mut last_t = 0.0;
        let mut last_s = 0.0;
        for (ev_t, v) in &line.speed {
            h += (ev_t - last_t) * last_s;
            last_t = *ev_t;
            last_s = v / 5.85;
        }
        h + (t - last_t) * last_s
    };

    for (i, line) in parsed.lines.iter().enumerate() {
        let x = line.move_x.last().map(|e| e.end / 2048.0 * 2.0 - 1.0).unwrap_or(0.0);
        let y = line.move_y.last().map(|e| (e.end / 1400.0 * 2.0 - 1.0) / aspect).unwrap_or(0.0);
        let rot = -line.rotate.last().map(|e| e.end).unwrap_or(0.0);
        let alpha = line.alpha.last().map(|e| e.end / 255.0).unwrap_or(1.0).clamp(0.0, 1.0);
        let m = Mat3::translation(Vec2::new(x, y)).mul(Mat3::rotation(rot.to_radians()));
        let floor = pec_floor(line, time);
        let pos = m.transform_point(Vec2::ZERO);
        snap.lines.push(LineSnapshot {
            index: i,
            name: format!("Line {i}"),
            parent: None,
            x: pos.x,
            y: pos.y,
            rotation: rot,
            scale_x: 1.0,
            scale_y: 1.0,
            alpha,
            texture: "line.png".into(),
            is_gif: false,
            gif: 0.0,
            text: String::new(),
            is_text: false,
            attach_ui: None,
            color: [1.0, 1.0, 1.0],
            cover: true,
            z_order: 0,
            visible: alpha > 0.0,
        });
        for (ni, note) in line.notes.iter().enumerate() {
            let note_time = bpm.time_beats(note.start_beat);
            let start_floor = pec_floor(line, note_time);
            let y_local = (start_floor - floor) * note.speed;
            let x_local = note.x_raw / 1024.0;
            let local = Mat3::translation(Vec2::new(x_local, y_local));
            let local = if note.above { local } else { local.mul(Mat3::rotation(std::f64::consts::PI)) };
            let world = m.mul(local);
            let pos = world.transform_point(Vec2::ZERO);
            let rot2 = world.m[3].atan2(world.m[0]).to_degrees();
            let is_hold = note.kind == 2;
            let hold_end_time = if is_hold { bpm.time_beats(note.end_beat) } else { note_time };
            let (hold_end_x, hold_end_y) = if is_hold {
                let end_distance = (pec_floor(line, hold_end_time) - floor) * note.speed;
                let end_world = world.transform_point(Vec2::new(0.0, end_distance - y_local));
                (end_world.x, end_world.y)
            } else {
                (pos.x, pos.y)
            };
            snap.notes.push(NoteSnapshot {
                line: i,
                index: ni,
                kind: match note.kind {
                    1 => "tap",
                    2 => "hold",
                    3 => "flick",
                    4 => "drag",
                    _ => "tap",
                }
                .to_string(),
                time: note_time,
                x: pos.x,
                y: pos.y,
                rotation: rot2,
                alpha,
                scale_x: note.width,
                scale_y: 1.0,
                tint: [1.0, 1.0, 1.0],
                above: note.above,
                fake: note.fake,
                is_hold,
                hold_end_time,
                hold_end_x,
                hold_end_y,
                texture: String::new(),
                visible: alpha > 0.0,
            });
        }
    }
    if let Some(extra) = &doc.extra {
        snapshot_extra(&mut snap, extra, time);
    }
    snap
}

// ---------------------------------------------------------------------------
// extra.json (effects + videos)
// ---------------------------------------------------------------------------

fn snapshot_extra(snap: &mut Snapshot, extra: &ExtraChart, time: f64) {
    let bpm = crate::effect::extra_bpm_list(extra);
    // Effects: resolve lazily; a broken effect is skipped (the checker reports it).
    for (i, e) in extra.effects.iter().enumerate() {
        let start = bpm.time_beats(e.start.beats());
        let end = bpm.time_beats(e.end.beats());
        let active = time >= start && time <= end;
        let mut uniforms = Vec::new();
        for (name, var) in &e.vars {
            if let Ok(anim) = crate::effect::uniform_anim_pub(var, &bpm) {
                if let Some(v) = anim.value_at(time) {
                    let values = match v {
                        crate::effect::UniformValue::Float(f) => vec![f],
                        crate::effect::UniformValue::Vec2(a, b) => vec![a, b],
                        crate::effect::UniformValue::Vec4(a, b, c, d) => vec![a, b, c, d],
                    };
                    uniforms.push(UniformSnapshot { name: name.clone(), values });
                }
            }
        }
        snap.effects.push(EffectSnapshot {
            index: i,
            name: e.shader.clone(),
            global: e.global,
            start,
            end,
            progress: if end > start { ((time - start) / (end - start)).clamp(0.0, 1.0) } else { 1.0 },
            active,
            uniforms,
        });
    }
    for (i, v) in extra.videos.iter().enumerate() {
        let alpha = crate::effect::uniform_anim_pub(&v.alpha, &bpm).ok().and_then(|a| a.value_at(time));
        let dim = crate::effect::uniform_anim_pub(&v.dim, &bpm).ok().and_then(|a| a.value_at(time));
        snap.videos.push(VideoSnapshot {
            index: i,
            path: v.path.clone(),
            scale: v.scale.clone(),
            start: bpm.time_beats(v.time.beats()),
            alpha: alpha.map(|v| v.as_float()).unwrap_or(1.0),
            dim: dim.map(|v| v.as_float()).unwrap_or(0.0),
            active: time >= bpm.time_beats(v.time.beats()),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ChartDocument;

    fn rpe_doc() -> ChartDocument {
        let mut doc = ChartDocument::new_rpe();
        let chart = doc.rpe.as_mut().unwrap();
        chart.bpm_list[0].bpm = 120.0;
        chart.judge_line_list[0].event_layers = vec![Some(RpeEventLayer {
            move_x_events: Some(vec![RpeEvent {
                start: 0.0,
                end: 0.0,
                start_time: TripleValue::Number(0.0),
                end_time: TripleValue::Number(0.0),
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                ..Default::default()
            }]),
            ..Default::default()
        })];
        chart.judge_line_list[0].notes = Some(vec![RpeNote {
            kind: 1,
            above: 1,
            alpha: 255,
            start_time: TripleValue::Number(0.0),
            end_time: TripleValue::Number(0.0),
            position_x: 0.0,
            size: 1.0,
            speed: 1.0,
            visible_time: 999999.0,
            ..Default::default()
        }]);
        doc
    }

    #[test]
    fn snapshot_is_deterministic_and_contains_notes() {
        let doc = rpe_doc();
        let a = snapshot(&doc, 1.0, 16.0 / 9.0);
        let b = snapshot(&doc, 1.0, 16.0 / 9.0);
        assert_eq!(a.lines.len(), 1);
        assert_eq!(a.notes.len(), 1);
        assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
        assert!((a.notes[0].x).abs() < 1e-9);
    }

    #[test]
    fn rpe_note_distance_uses_speed_events() {
        let mut doc = rpe_doc();
        let chart = doc.rpe.as_mut().unwrap();
        chart.judge_line_list[0].event_layers[0].as_mut().unwrap().speed_events = Some(vec![RpeSpeedEvent {
            start: 1.0,
            end: 1.0,
            start_time: TripleValue::Number(0.0),
            end_time: TripleValue::Number(100.0),
            ..Default::default()
        }]);
        chart.judge_line_list[0].notes.as_mut().unwrap()[0].start_time = TripleValue::Number(1.0);
        let s = snapshot(&doc, 0.0, 16.0 / 9.0);
        // floor(1 beat) = 0.5s * SPEED_RATIO; note distance = floor * speed.
        let expected = 0.5 * crate::runtime::RPE_SPEED_RATIO;
        assert!((s.notes[0].y - expected).abs() < 1e-9, "{} vs {}", s.notes[0].y, expected);
    }

    #[test]
    fn official_note_position_matches_units() {
        let mut doc = ChartDocument::new_official();
        let chart = doc.official.as_mut().unwrap();
        chart.judge_line_list[0].bpm = 120.0;
        chart.judge_line_list[0].notes_above.push(OfficialNote {
            kind: 1,
            time: 32.0,
            hold_time: 0.0,
            position_x: 8.0,
            speed: 1.0,
            floor_position: 0.0,
            ..Default::default()
        });
        let s = snapshot(&doc, 0.0, 16.0 / 9.0);
        // 32 ticks at 120 bpm = 0.5s; note at 1 beat -> floor = 0.5 * 0.6 * 1.875 * ... 
        assert!((s.notes[0].x - 8.0 * OFFICIAL_NOTE_X).abs() < 1e-9);
    }

    #[test]
    fn official_v1_packed_coordinates_decode() {
        let mut doc = ChartDocument::new_official();
        let chart = doc.official.as_mut().unwrap();
        chart.format_version = 1;
        // x = 440 / 880 = 0.5, y = 220 / 520.
        let packed_x = 440 * 1000 + 220;
        chart.judge_line_list[0].move_events.push(OfficialEvent {
            start_time: 0.0,
            end_time: 1000.0,
            start: packed_x as f64,
            end: packed_x as f64,
            start2: packed_x as f64,
            end2: packed_x as f64,
            ..Default::default()
        });
        let s = snapshot(&doc, 0.0, 16.0 / 9.0);
        // x = -1 + 2*0.5 = 0.
        assert!(s.lines[0].x.abs() < 1e-9, "x = {}", s.lines[0].x);
        // y = (-1 + 2*(220/520)) / aspect.
        let expected = (-1.0 + 2.0 * (220.0 / 520.0)) / (16.0 / 9.0);
        assert!((s.lines[0].y - expected).abs() < 1e-9, "y = {}", s.lines[0].y);
    }

    #[test]
    fn gif_progress_follows_gif_events() {
        let mut doc = rpe_doc();
        let chart = doc.rpe.as_mut().unwrap();
        chart.judge_line_list[0].is_gif = true;
        chart.judge_line_list[0].extended = Some(RpeExtendedEvents {
            gif_events: Some(vec![RpeEvent {
                start: 0.0,
                end: 1.0,
                start_time: TripleValue::Number(0.0),
                end_time: TripleValue::Number(4.0),
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                ..Default::default()
            }]),
            ..Default::default()
        });
        // Linear easing: half-way through the event -> 0.5.
        let s = snapshot(&doc, 1.0, 16.0 / 9.0);
        assert!(s.lines[0].is_gif);
        assert!((s.lines[0].gif - 0.5).abs() < 1e-6, "gif = {}", s.lines[0].gif);
        // Before the event: 0.
        let s0 = snapshot(&doc, 0.0, 16.0 / 9.0);
        assert!(s0.lines[0].gif.abs() < 1e-6);
    }

    #[test]
    fn incline_narrows_x_with_distance() {
        let mut doc = rpe_doc();
        let chart = doc.rpe.as_mut().unwrap();
        chart.judge_line_list[0].event_layers[0].as_mut().unwrap().speed_events = Some(vec![RpeSpeedEvent {
            start: 1.0,
            end: 1.0,
            start_time: TripleValue::Number(0.0),
            end_time: TripleValue::Number(100.0),
            ..Default::default()
        }]);
        let note = &mut chart.judge_line_list[0].notes.as_mut().unwrap()[0];
        note.position_x = 100.0;
        note.start_time = TripleValue::Number(1.0);
        chart.judge_line_list[0].extended = Some(RpeExtendedEvents {
            incline_events: Some(vec![RpeEvent {
                start: 30.0,
                end: 30.0,
                start_time: TripleValue::Number(0.0),
                end_time: TripleValue::Number(100.0),
                easing_type: 1,
                easing_left: 0.0,
                easing_right: 1.0,
                ..Default::default()
            }]),
            ..Default::default()
        });
        let s = snapshot(&doc, 0.0, 16.0 / 9.0);
        let base_x = 100.0 / crate::runtime::RPE_WIDTH * 2.0;
        let distance = 0.5 * crate::runtime::RPE_SPEED_RATIO;
        let expected = base_x * (1.0 - 30.0_f64.to_radians().sin() * distance * 1.25);
        assert!((s.notes[0].x - expected).abs() < 1e-9, "{} vs {}", s.notes[0].x, expected);
    }

    #[test]
    fn block_snapshot_follows_phases() {
        let mut doc = ChartDocument::new_official();
        let chart = doc.official.as_mut().unwrap();
        chart.block_area_list.push(OfficialBlockArea {
            top_right_percentage: RpeAnchor::new(0.52, 0.52),
            bottom_left_percentage: RpeAnchor::new(0.48, 0.48),
            appear_time: 0.0,
            enable_time: 1.0,
            disable_time: 5.0,
            disappear_time: 10.0,
            ..Default::default()
        });
        let before = snapshot(&doc, -1.0, 2.0);
        assert!(!before.blocks[0].visible);
        let during = snapshot(&doc, 0.25, 2.0);
        assert!(during.blocks[0].visible);
        assert!(!during.blocks[0].active);
        assert!((during.blocks[0].alpha - 0.5).abs() < 1e-9);
        let active = snapshot(&doc, 2.0, 2.0);
        assert!(active.blocks[0].active);
    }
}
