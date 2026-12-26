//! The unified chart runtime.
//!
//! The editor preview, the timeline, curve editing, full-screen play, AutoPlay,
//! immersive recording and the compatibility checker all resolve a chart at a
//! time through this module. A given time point and chart therefore always
//! produce the same state, independent of which module asked.
//!
//! Nothing here mutates the document; evaluation is pure.

use crate::model::*;
use crate::parse::official_seconds_per_tick;
use crate::time::BpmList;
use crate::tween::{rpe_easing_fn, BlockEase, ClampedTween, RPE_TWEEN_MAP};
use crate::math::{Mat3, Vec2};

/// Height ratio used by the reference runtime for note displacement.
pub const HEIGHT_RATIO: f64 = 0.83175;

/// RPE speed-event unit factor: `10 / 45 / HEIGHT_RATIO`.
pub const RPE_SPEED_RATIO: f64 = 10.0 / 45.0 / HEIGHT_RATIO;

/// RPE canvas dimensions.
pub const RPE_WIDTH: f64 = 1350.0;
pub const RPE_HEIGHT: f64 = 900.0;

/// Official note X unit: position_x is scaled by `2 * 9 / 160`.
pub const OFFICIAL_NOTE_X_SCALE: f64 = 2.0 * 9.0 / 160.0;

/// A resolved segment of an event curve.
#[derive(Clone, Copy, Debug)]
struct Segment {
    start_time: f64,
    end_time: f64,
    start: f64,
    end: f64,
    raw: u8,
    left: f64,
    right: f64,
    bezier: Option<(f64, f64, f64, f64)>,
}

impl Segment {
    fn value(&self, t: f64) -> f64 {
        if t <= self.start_time {
            return self.start;
        }
        if t >= self.end_time {
            return self.end;
        }
        if let Some((p1x, p1y, p2x, p2y)) = self.bezier {
            let b = crate::tween::BezierTween::new((p1x, p1y), (p2x, p2y));
            let span = (self.end_time - self.start_time).max(1e-12);
            let p = (t - self.start_time) / span;
            return self.start + b.y(p) * (self.end - self.start);
        }
        let span = (self.end_time - self.start_time).max(1e-12);
        let p = (t - self.start_time) / span;
        let curve = if self.left.abs() < 1e-5 && (self.right - 1.0).abs() < 1e-5 {
            crate::tween::TWEEN_FUNCTIONS[self.raw as usize](p)
        } else {
            ClampedTween::new(self.raw, (self.left, self.right)).y(p)
        };
        self.start + curve * (self.end - self.start)
    }
}

/// A time-ordered event curve built from RPE normal events.
#[derive(Clone, Debug, Default)]
pub struct EventCurve {
    segments: Vec<Segment>,
}

impl EventCurve {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn from_events(events: &[RpeEvent], bpm: &BpmList) -> Self {
        let mut segs = Vec::new();
        for e in events {
            let st = bpm.time_beats(e.start_time.beats());
            let en = bpm.time_beats(e.end_time.beats());
            let bezier = if e.bezier != 0 {
                Some((e.bezier_points[0], e.bezier_points[1], e.bezier_points[2], e.bezier_points[3]))
            } else {
                None
            };
            segs.push(Segment {
                start_time: st,
                end_time: en,
                start: e.start,
                end: e.end,
                raw: RPE_TWEEN_MAP[e.easing_type.clamp(0, 29) as usize],
                left: e.easing_left,
                right: e.easing_right,
                bezier,
            });
        }
        EventCurve { segments: segs }
    }

    /// Evaluate at `t`. Before the first segment uses the first start value;
    /// after the last uses the last end value.
    pub fn value(&self, t: f64) -> f64 {
        if self.segments.is_empty() {
            return 0.0;
        }
        // Find the last segment whose start_time <= t.
        let idx = self
            .segments
            .partition_point(|s| s.start_time <= t)
            .saturating_sub(1);
        let seg = &self.segments[idx];
        if t >= seg.end_time && idx + 1 < self.segments.len() {
            // The next segment has not started; hold this segment's end.
            return seg.end;
        }
        seg.value(t)
    }
}

/// Additive evaluation across event layers (RPE semantics: layers sum).
pub fn evaluate_event_layers(
    layers: &[Option<RpeEventLayer>],
    get: impl Fn(&RpeEventLayer) -> &Option<Vec<RpeEvent>>,
    bpm: &BpmList,
    t: f64,
) -> f64 {
    layers
        .iter()
        .flatten()
        .filter_map(|l| get(l).as_ref().filter(|es| !es.is_empty()))
        .map(|es| EventCurve::from_events(es, bpm).value(t))
        .sum()
}

/// RPE alpha (0..255 -> 0..1).
pub fn rpe_alpha(layers: &[Option<RpeEventLayer>], bpm: &BpmList, t: f64) -> f64 {
    evaluate_event_layers(layers, |l| &l.alpha_events, bpm, t) / 255.0
}

/// RPE rotation (degrees). The reference negates the stored rotate events.
pub fn rpe_rotation(layers: &[Option<RpeEventLayer>], bpm: &BpmList, t: f64) -> f64 {
    -evaluate_event_layers(layers, |l| &l.rotate_events, bpm, t)
}

/// RPE move X in engine units (canvas width 2.0).
pub fn rpe_move_x(layers: &[Option<RpeEventLayer>], bpm: &BpmList, t: f64) -> f64 {
    evaluate_event_layers(layers, |l| &l.move_x_events, bpm, t) * 2.0 / RPE_WIDTH
}

/// RPE move Y in engine units (canvas height 2.0).
pub fn rpe_move_y(layers: &[Option<RpeEventLayer>], bpm: &BpmList, t: f64) -> f64 {
    evaluate_event_layers(layers, |l| &l.move_y_events, bpm, t) * 2.0 / RPE_HEIGHT
}

/// RPE note visibility: alpha at the note time, or 0 if before `visibleTime`.
pub fn rpe_note_alpha(note: &RpeNote, bpm: &BpmList, t: f64) -> f64 {
    // `visibleTime` is a lead time: the note becomes visible that many seconds
    // before its own time. The default 999999 means "always visible".
    // (ReChigros culls with `noteTime - chartTime > visibleTime`.)
    let note_time = bpm.time_beats(note.start_time.beats());
    let visible = note.visible_time >= 999_999.0 || t >= note_time - note.visible_time;
    if visible {
        (note.alpha as f64).min(255.0) / 255.0
    } else {
        0.0
    }
}

/// RPE note X in engine units (canvas width 2.0).
pub fn rpe_note_x(note: &RpeNote) -> f64 {
    note.position_x / (RPE_WIDTH / 2.0)
}

/// RPE note actual Y offset: `yOffset * speed`, in engine units.
pub fn rpe_note_y_offset(note: &RpeNote) -> f64 {
    note.y_offset * 2.0 / RPE_HEIGHT * note.speed
}

/// RPE judge-line floor position at `t`.
///
/// Each event layer contributes a piecewise-linear speed curve; layers are
/// summed (the reference chains `Anim`s additively), and the integral is
/// scaled by `SPEED_RATIO = 10 / 45 / HEIGHT_RATIO`.
pub fn rpe_speed_height(events_layers: &[Option<RpeEventLayer>], bpm: &BpmList, t: f64) -> f64 {
    // Breakpoints: every event start/end in seconds.
    let mut bps: Vec<f64> = Vec::new();
    for layer in events_layers.iter().flatten() {
        if let Some(es) = layer.speed_events.as_ref() {
            for e in es {
                bps.push(bpm.time_beats(e.start_time.beats()));
                bps.push(bpm.time_beats(e.end_time.beats()));
            }
        }
    }
    bps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    bps.dedup();

    // Summed instantaneous speed at `time`.
    let speed_sum = |time: f64| -> f64 {
        let mut s = 0.0;
        for layer in events_layers.iter().flatten() {
            if let Some(es) = layer.speed_events.as_ref() {
                for e in es {
                    let st = bpm.time_beats(e.start_time.beats());
                    let en = bpm.time_beats(e.end_time.beats());
                    if time < st {
                        continue;
                    }
                    if time >= en {
                        s += e.end;
                    } else {
                        let p = (time - st) / (en - st).max(1e-12);
                        s += e.start + (e.end - e.start) * p;
                    }
                }
            }
        }
        s
    };

    let mut height = 0.0;
    let mut last = 0.0;
    let mut cur = speed_sum(0.0);
    for b in bps {
        if b > t {
            break;
        }
        if b > last {
            let ns = speed_sum(b);
            height += (b - last) * (cur + ns) / 2.0;
            cur = ns;
            last = b;
        }
    }
    if t > last {
        let ns = speed_sum(t);
        height += (t - last) * (cur + ns) / 2.0;
    }
    height * RPE_SPEED_RATIO
}

/// Official floor position at `t`.
///
/// Mirrors `parse_speed_events` in the reference: every event but the last
/// contributes `(end - start) * r * value`; the last one continues linearly.
/// The result is divided by `HEIGHT_RATIO`.
pub fn official_speed_height(speed_events: &[OfficialSpeedEvent], bpm: f64, t: f64) -> f64 {
    if speed_events.is_empty() {
        return 0.0;
    }
    let r = official_seconds_per_tick(bpm);
    let mut pos = 0.0;
    let mut points: Vec<(f64, f64)> = Vec::new();
    for e in speed_events.iter().take(speed_events.len().saturating_sub(1)) {
        points.push((e.start_time * r, pos));
        pos += (e.end_time - e.start_time) * r * e.value;
    }
    let last = speed_events.last().unwrap();
    points.push((last.start_time * r, pos));
    // Extend linearly with the last event's value.
    let end_t = points.last().unwrap().0;
    let tail = if t > end_t { (t - end_t) * last.value } else { 0.0 };
    // Interpolate `pos` up to `t`.
    let mut height = tail;
    for w in points.windows(2) {
        let (t0, p0) = w[0];
        let (t1, p1) = w[1];
        if t >= t1 {
            height += p1 - p0;
        } else if t > t0 {
            let f = (t - t0) / (t1 - t0).max(1e-12);
            height += (p1 - p0) * f;
            break;
        } else {
            break;
        }
    }
    height / HEIGHT_RATIO
}

/// Official note start height: the line floor at the note time.
pub fn official_note_start_height(speed_events: &[OfficialSpeedEvent], bpm: f64, note_time: f64) -> f64 {
    official_speed_height(speed_events, bpm, note_time)
}

// ---------------------------------------------------------------------------
// Official block area transform
// ---------------------------------------------------------------------------

/// Official block phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockPhase {
    Hidden,
    Disabled,
    Active,
}

/// Resolved block geometry at a time.
#[derive(Clone, Copy, Debug)]
pub struct BlockTransform {
    pub center: Vec2,
    pub size: Vec2,
    pub rotation: f64,
}

/// Map screen percentages into chart space (x right, y up).
fn anchor_to_vec(a: &RpeAnchor) -> Vec2 {
    Vec2::new(a.x, a.y)
}

fn pct_to_chart(p: Vec2, aspect: f64) -> Vec2 {
    Vec2::new(2.0 * p.x - 1.0, (2.0 * p.y - 1.0) / aspect)
}

/// The last event index whose `time <= t`, or `None` before the first.
fn last_index<T>(events: &[T], t: f64, time: impl Fn(&T) -> f64) -> Option<usize> {
    events
        .partition_point(|e| time(e) <= t)
        .checked_sub(1)
}

fn norm(cur: f64, next: f64, t: f64) -> f64 {
    if next <= cur {
        1.0
    } else {
        (t - cur) / (next - cur)
    }
}

fn scale_center(center: Vec2, anchor: Vec2, next: Vec2, current: Vec2) -> Vec2 {
    let div = |a: f64, b: f64| if b.abs() < 1e-30 { 1.0 } else { a / b };
    anchor + Vec2::new(
        div(next.x, current.x) * (center.x - anchor.x),
        div(next.y, current.y) * (center.y - anchor.y),
    )
}

fn rotate_center(center: Vec2, anchor: Vec2, delta: f64) -> Vec2 {
    let (s, c) = delta.sin_cos();
    anchor + Vec2::new(c * (center.x - anchor.x) - s * (center.y - anchor.y), s * (center.x - anchor.x) + c * (center.y - anchor.y))
}

impl OfficialBlockArea {
    pub fn phase(&self, t: f64) -> BlockPhase {
        if t < self.appear_time || t >= self.disappear_time {
            BlockPhase::Hidden
        } else if self.enable_time <= t && t < self.disable_time {
            BlockPhase::Active
        } else {
            BlockPhase::Disabled
        }
    }

    pub fn is_active(&self, t: f64) -> bool {
        self.phase(t) == BlockPhase::Active
    }

    /// Resolve the animated rectangle at `t`, matching the native client.
    pub fn transform(&self, t: f64, aspect: f64) -> BlockTransform {
        let bl = pct_to_chart(Vec2::new(self.bottom_left_percentage.x, self.bottom_left_percentage.y), aspect);
        let tr = pct_to_chart(Vec2::new(self.top_right_percentage.x, self.top_right_percentage.y), aspect);
        let base_size = Vec2::new(tr.x - bl.x, tr.y - bl.y);
        let c = Vec2::new((bl.x + tr.x) * 0.5, (bl.y + tr.y) * 0.5);

        // Scale
        let scale = self.scale_at(t);
        let mut center = c;
        if let Some(i) = last_index(&self.scale_events, t, |e| e.time) {
            for k in 0..i {
                let anchor = pct_to_chart(Vec2::new(self.scale_events[k].anchor.x, self.scale_events[k].anchor.y), aspect);
                center = scale_center(center, anchor, anchor_to_vec(&self.scale_events[k + 1].scale), anchor_to_vec(&self.scale_events[k].scale));
            }
            if i + 1 < self.scale_events.len() {
                let anchor = pct_to_chart(Vec2::new(self.scale_events[i].anchor.x, self.scale_events[i].anchor.y), aspect);
                center = scale_center(center, anchor, scale, anchor_to_vec(&self.scale_events[i].scale));
            }
        }
        // Rotate
        let rotation = self.rotation_at(t);
        if let Some(i) = last_index(&self.rotate_events, t, |e| e.time) {
            for k in 0..i {
                let anchor = pct_to_chart(Vec2::new(self.rotate_events[k].anchor.x, self.rotate_events[k].anchor.y), aspect);
                center = rotate_center(center, anchor, (self.rotate_events[k + 1].rotation - self.rotate_events[k].rotation).to_radians());
            }
            if i + 1 < self.rotate_events.len() {
                let anchor = pct_to_chart(Vec2::new(self.rotate_events[i].anchor.x, self.rotate_events[i].anchor.y), aspect);
                center = rotate_center(center, anchor, (rotation - self.rotate_events[i].rotation).to_radians());
            }
        }
        // Move
        if let Some(m) = self.move_center(t, aspect) {
            center = center + (m - c);
        }

        BlockTransform {
            center,
            size: Vec2::new((base_size.x * scale.x).abs(), (base_size.y * scale.y).abs()),
            rotation,
        }
    }

    fn scale_at(&self, t: f64) -> Vec2 {
        let ev = &self.scale_events;
        if ev.is_empty() {
            return Vec2::new(1.0, 1.0);
        }
        match last_index(ev, t, |e| e.time) {
            None => Vec2::new(1.0, 1.0),
            Some(i) if i + 1 >= ev.len() => anchor_to_vec(&ev[i].scale),
            Some(i) => {
                let cur = &ev[i];
                let next = &ev[i + 1];
                let nx = norm(cur.time, next.time, t);
                let px = BlockEase::from_index(cur.ease_type_x).evaluate(nx);
                let py = BlockEase::from_index(cur.ease_type_y).evaluate(nx);
                Vec2::new(
                    cur.scale.x + px * (next.scale.x - cur.scale.x),
                    cur.scale.y + py * (next.scale.y - cur.scale.y),
                )
            }
        }
    }

    fn rotation_at(&self, t: f64) -> f64 {
        let ev = &self.rotate_events;
        if ev.is_empty() {
            return 0.0;
        }
        match last_index(ev, t, |e| e.time) {
            None => 0.0,
            Some(i) if i + 1 >= ev.len() => ev[i].rotation,
            Some(i) => {
                let cur = &ev[i];
                let next = &ev[i + 1];
                let p = BlockEase::from_index(cur.ease_type).evaluate(norm(cur.time, next.time, t));
                cur.rotation + p * (next.rotation - cur.rotation)
            }
        }
    }

    fn move_center(&self, t: f64, aspect: f64) -> Option<Vec2> {
        let ev = &self.move_events;
        if ev.is_empty() {
            return None;
        }
        let p = match last_index(ev, t, |e| e.time) {
            None => return None,
            Some(i) if i + 1 >= ev.len() => anchor_to_vec(&ev[i].end_position),
            Some(i) => {
                let cur = &ev[i];
                let next = &ev[i + 1];
                let nx = norm(cur.time, next.time, t);
                let px = BlockEase::from_index(cur.ease_type_x).evaluate(nx);
                let py = BlockEase::from_index(cur.ease_type_y).evaluate(nx);
                Vec2::new(
                    cur.end_position.x + px * (next.end_position.x - cur.end_position.x),
                    cur.end_position.y + py * (next.end_position.y - cur.end_position.y),
                )
            }
        };
        Some(pct_to_chart(p, aspect))
    }

    /// Model matrix mapping the unit quad onto the current rect, in chart space.
    pub fn matrix(&self, t: f64, aspect: f64) -> Mat3 {
        let tr = self.transform(t, aspect);
        Mat3::translation(tr.center)
            .mul(Mat3::rotation(tr.rotation.to_radians()))
            .mul(Mat3::scale(tr.size.x, tr.size.y))
    }
}

// ---------------------------------------------------------------------------
// Controls
// ---------------------------------------------------------------------------

/// Control keyframe value at a distance (the Controls independent variable).
pub fn control_value(events: &[RpeCtrlEvent], distance: f64) -> f64 {
    if events.is_empty() {
        return 1.0;
    }
    // First keyframe anchors at x=0 with its value.
    let mut kfs: Vec<(f64, f64, u8)> = events
        .iter()
        .map(|e| {
            let val = e.value.get("alpha").or_else(|| e.value.get("size")).or_else(|| e.value.get("pos"))
                .or_else(|| e.value.get("y")).or_else(|| e.value.get("skew")).copied().unwrap_or(1.0);
            (e.x, val, e.easing.clamp(1, 29) as u8)
        })
        .collect();
    kfs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let idx = kfs.partition_point(|k| k.0 <= distance).saturating_sub(1);
    if idx + 1 >= kfs.len() {
        return kfs[idx].1;
    }
    let (x0, v0, e0) = kfs[idx];
    let (x1, v1, _) = kfs[idx + 1];
    let span = (x1 - x0).max(1e-12);
    let p = (distance - x0) / span;
    let curve = rpe_easing_fn(e0 as i64)(p);
    v0 + curve * (v1 - v0)
}

/// Control helpers by field name.
pub fn control_alpha(events: &[RpeCtrlEvent], distance: f64) -> f64 {
    control_value(events, distance)
}
pub fn control_size(events: &[RpeCtrlEvent], distance: f64) -> f64 {
    control_value(events, distance)
}
pub fn control_pos(events: &[RpeCtrlEvent], distance: f64) -> f64 {
    control_value(events, distance)
}

/// Companion helper: total control alpha combined with a note's own alpha.
pub fn final_note_alpha(note_alpha: f64, control_alpha_value: f64) -> f64 {
    (note_alpha * control_alpha_value).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn triple(b: i64, m: i64, s: i64) -> TripleValue {
        TripleValue::Array(vec![Value::from(b), Value::from(m), Value::from(s)])
    }

    fn ev(st: TripleValue, en: TripleValue, start: f64, end: f64, easing: i64) -> RpeEvent {
        RpeEvent {
            start_time: st,
            end_time: en,
            start,
            end,
            easing_type: easing,
            easing_left: 0.0,
            easing_right: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn rpe_curve_linear_endpoints() {
        let bpm = BpmList::new(vec![(0.0, 120.0)]);
        let ev = vec![ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 100.0, 1)];
        let curve = EventCurve::from_events(&ev, &bpm);
        // 1 beat at 120 bpm = 0.5 s, so the segment spans 0..1 s.
        assert!(curve.value(0.0).abs() < 1e-9);
        assert_eq!(curve.value(0.5), 50.0);
        assert_eq!(curve.value(1.0), 100.0);
        assert_eq!(curve.value(5.0), 100.0);
    }

    #[test]
    fn rpe_additive_layers_sum() {
        let bpm = BpmList::new(vec![(0.0, 120.0)]);
        let e1 = ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 10.0, 1);
        let e2 = ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 20.0, 1);
        let layers = vec![
            Some(RpeEventLayer { alpha_events: Some(vec![e1]), ..Default::default() }),
            Some(RpeEventLayer { alpha_events: Some(vec![e2]), ..Default::default() }),
        ];
        // alpha sums raw then /255
        assert!((rpe_alpha(&layers, &bpm, 1.0) - 30.0 / 255.0).abs() < 1e-9);
    }

    #[test]
    fn official_block_phases_and_transform() {
        let area = OfficialBlockArea {
            top_right_percentage: RpeAnchor::new(0.52, 0.52),
            bottom_left_percentage: RpeAnchor::new(0.48, 0.48),
            appear_time: 0.0,
            enable_time: 0.5,
            disable_time: 10.0,
            disappear_time: 20.0,
            ..Default::default()
        };
        assert_eq!(area.phase(-1.0), BlockPhase::Hidden);
        assert_eq!(area.phase(0.4), BlockPhase::Disabled);
        assert_eq!(area.phase(1.0), BlockPhase::Active);
        assert_eq!(area.phase(10.0), BlockPhase::Disabled);
        assert_eq!(area.phase(20.0), BlockPhase::Hidden);
        let tr = area.transform(50.0, 2.0);
        assert!(tr.center.x.abs() < 1e-6);
        assert!(tr.center.y.abs() < 1e-6);
        assert!((tr.size.x - 0.08).abs() < 1e-6);
        assert!((tr.size.y - 0.04).abs() < 1e-6);
    }

    #[test]
    fn official_block_hold_and_jump_easings() {
        // Zero (13) holds at 0, One (14) jumps to 1.
        assert!((BlockEase::from_index(13).evaluate(0.3)).abs() < 1e-9);
        assert!((BlockEase::from_index(14).evaluate(0.3) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn official_block_rotation_orbits_anchor() {
        let area = OfficialBlockArea {
            top_right_percentage: RpeAnchor::new(0.52, 0.52),
            bottom_left_percentage: RpeAnchor::new(0.48, 0.48),
            rotate_events: vec![
                OfficialBlockRotateEvent {
                    anchor: RpeAnchor::new(1.0, 0.5),
                    time: 0.0,
                    ease_type: 0,
                    rotation: 0.0,
                    ..Default::default()
                },
                OfficialBlockRotateEvent {
                    anchor: RpeAnchor::new(1.0, 0.5),
                    time: 10.0,
                    ease_type: 0,
                    rotation: 90.0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let tr = area.transform(10.0, 2.0);
        assert!((tr.rotation - 90.0).abs() < 1e-6);
        assert!((tr.center.x - 1.0).abs() < 1e-6);
        assert!((tr.center.y - -1.0).abs() < 1e-6);
    }

    #[test]
    fn controls_evaluate_by_distance() {
        let events = vec![
            RpeCtrlEvent { x: 0.0, value: [("alpha".to_string(), 1.0)].into_iter().collect(), ..Default::default() },
            RpeCtrlEvent { x: 100.0, value: [("alpha".to_string(), 0.5)].into_iter().collect(), easing: 1, ..Default::default() },
        ];
        assert_eq!(control_alpha(&events, 0.0), 1.0);
        assert_eq!(control_alpha(&events, 100.0), 0.5);
    }

    #[test]
    fn official_speed_height_integrates() {
        let evs = vec![OfficialSpeedEvent {
            start_time: 0.0,
            end_time: 10.0,
            value: 1.0,
            ..Default::default()
        }];
        // A single (last) speed event extends linearly in *seconds* and the
        // result is divided by HEIGHT_RATIO, matching the reference parser.
        let expected = 10.0 / HEIGHT_RATIO;
        assert!((official_speed_height(&evs, 120.0, 10.0) - expected).abs() < 1e-9);
    }
}
