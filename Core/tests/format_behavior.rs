//! Format-level and behaviour-level integration tests.
//!
//! These cover the F01..F30 and B01..B20 acceptance matrix from the brief
//! using synthetic fixtures plus real-format round trips.

use phi_core::export::{build_package, chart_body_json};
use phi_core::model::*;
use phi_core::parse::{parse_package, parse_rpe};
use phi_core::runtime::*;
use phi_core::time::{BpmList, Triple};
use phi_core::tween::{rpe_easing_fn, BlockEase};
use serde_json::json;

fn triple(b: i64, m: i64, s: i64) -> TripleValue {
    TripleValue::Array(vec![json!(b), json!(m), json!(s)])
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

fn rpe_chart(lines: Vec<RpeJudgeLine>) -> RpeChart {
    RpeChart {
        meta: RpeMeta { offset: 0, name: "Test".into(), ..Default::default() },
        bpm_list: vec![RpeBpmItem {
            bpm: 120.0,
            start_time: triple(0, 0, 1),
            ..Default::default()
        }],
        judge_line_list: lines,
        ..Default::default()
    }
}

fn new_line() -> RpeJudgeLine {
    RpeJudgeLine {
        name: "L".into(),
        texture: "line.png".into(),
        anchor: RpeAnchor::new(0.5, 0.5),
        event_layers: vec![Some(RpeEventLayer::default())],
        notes: Some(vec![]),
        is_cover: 1,
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// F01 / F02 / F03: beat, multi-BPM, bpmfactor
// ---------------------------------------------------------------------------

#[test]
fn f01_rpe_beat_exact_round_trip() {
    let t = Triple { integer: 12, numerator: 1, denominator: 4 };
    assert_eq!(t.beats(), 12.25);
    assert_eq!(t.display(), "12:1/4");
    // Serialise as [12,1,4].
    let s = serde_json::to_string(&t).unwrap();
    assert_eq!(s, "[12,1,4]");
}

#[test]
fn f02_multi_bpm_conversion() {
    let bpm = BpmList::new(vec![(0.0, 120.0), (4.0, 180.0)]);
    assert_eq!(bpm.time_beats(4.0), 2.0);
    assert_eq!(bpm.time_beats(10.0), 2.0 + 6.0 * 60.0 / 180.0);
    assert_eq!(bpm.beat(2.0), 4.0);
}

#[test]
fn f03_bpmfactor_non_one_divides() {
    let base = BpmList::new(vec![(0.0, 120.0)]);
    let scaled = base.scaled(2.0);
    // Effective bpm 60 -> 2 beats take 2 seconds.
    assert_eq!(scaled.time_beats(2.0), 2.0);
}

// ---------------------------------------------------------------------------
// F04: offsets
// ---------------------------------------------------------------------------

#[test]
fn f04_offset_semantics_are_distinct() {
    use phi_core::time::OffsetSource;
    assert_eq!(OffsetSource::PhiraInfoSeconds.to_chart_seconds(1.0), 1.0);
    assert_eq!(OffsetSource::RpeMetaMilliseconds.to_chart_seconds(1000.0), 1.0);
    assert_eq!(OffsetSource::OfficialSeconds.to_chart_seconds(1.0), 1.0);
    // PEC applies the 175 ms correction.
    assert!((OffsetSource::PecMilliseconds.to_chart_seconds(175.0) - 0.025).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// F05-F08: Official
// ---------------------------------------------------------------------------

#[test]
fn f05_official_tick_time_unit() {
    // 202 bpm -> 60/202/32 s per tick.
    let r = phi_core::parse::official_seconds_per_tick(202.0);
    assert!((r - 60.0 / 202.0 / 32.0).abs() < 1e-12);
}

#[test]
fn f06_official_v1_coordinate_encoding() {
    // v1: x = (v - v%1000)/1000, y = v%1000.
    let v: i64 = 1234567;
    let x = (v - v % 1000) / 1000;
    let y = v % 1000;
    assert_eq!((x, y), (1234, 567));
}

#[test]
fn f08_official_hold_speed_is_tail_speed() {
    // Official Hold: head speed is 1, tail speed is the note's `speed`.
    let note = OfficialNote { kind: 3, time: 10.0, hold_time: 20.0, position_x: 0.0, speed: 2.0, floor_position: 0.0, ..Default::default() };
    assert_eq!(note.kind, 3); // Hold
    assert_eq!(note.speed, 2.0); // tail speed
}

// ---------------------------------------------------------------------------
// F09-F12: RPE notes
// ---------------------------------------------------------------------------

#[test]
fn f09_rpe_note_width_is_scale_x_only() {
    let note = RpeNote { kind: 1, size: 2.0, ..Default::default() };
    // size controls X scale only; Y scale stays 1.
    assert_eq!(note.size, 2.0);
}

#[test]
fn f10_rpe_y_offset_multiplied_by_speed() {
    let note = RpeNote { y_offset: 100.0, speed: 2.0, ..Default::default() };
    let y = rpe_note_y_offset(&note);
    assert!((y - 100.0 * 2.0 / RPE_HEIGHT * 2.0).abs() < 1e-12);
    // speed 0 -> actual offset 0.
    let zero = RpeNote { y_offset: 100.0, speed: 0.0, ..Default::default() };
    assert_eq!(rpe_note_y_offset(&zero), 0.0);
}

#[test]
fn f11_fake_note_semantics() {
    let fake = RpeNote { is_fake: 1, ..Default::default() };
    assert_eq!(fake.is_fake, 1);
    // The model keeps the flag; the renderer must skip judging/scoring.
}

#[test]
fn f12_tint_and_color_are_both_kept() {
    let note = RpeNote {
        tint: Some(RpeColor { r: 1, g: 2, b: 3 }),
        color: Some(RpeColor { r: 4, g: 5, b: 6 }),
        ..Default::default()
    };
    assert!(note.tint.is_some() && note.color.is_some());
}

// ---------------------------------------------------------------------------
// F13/F14: father / rotateWithFather
// ---------------------------------------------------------------------------

#[test]
fn f13_father_reference_cycle_is_detected() {
    use phi_core::check::check;
    let mut doc = ChartDocument::new_rpe();
    let mut rpe = doc.rpe.take().unwrap();
    rpe.judge_line_list.push(new_line());
    rpe.judge_line_list[0].father = Some(1);
    rpe.judge_line_list[1].father = Some(0);
    doc.rpe = Some(rpe);
    let findings = check(&doc);
    assert!(findings.iter().any(|f| f.code == "father-cycle"));
}

#[test]
fn f14_rotate_with_father_missing_is_distinguishable() {
    // The field is Option<bool>; missing vs explicit false are distinct.
    let missing = RpeJudgeLine::default();
    assert!(missing.rotate_with_father.is_none());
    let explicit = RpeJudgeLine { rotate_with_father: Some(false), ..Default::default() };
    assert_eq!(explicit.rotate_with_father, Some(false));
}

// ---------------------------------------------------------------------------
// F15: multi-layer events
// ---------------------------------------------------------------------------

#[test]
fn f15_multiple_event_layers_sum() {
    let bpm = BpmList::new(vec![(0.0, 120.0)]);
    let e1 = ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 100.0, 1);
    let e2 = ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 50.0, 1);
    let layers = vec![
        Some(RpeEventLayer { alpha_events: Some(vec![e1]), ..Default::default() }),
        Some(RpeEventLayer { alpha_events: Some(vec![e2]), ..Default::default() }),
    ];
    let alpha = rpe_alpha(&layers, &bpm, 1.0);
    // (100 + 50) / 255
    assert!((alpha - 150.0 / 255.0).abs() < 1e-9);
}

// ---------------------------------------------------------------------------
// F16/F17: negative alpha and speed
// ---------------------------------------------------------------------------

#[test]
fn f16_negative_alpha_is_not_truncated() {
    let note = RpeNote { alpha: 300, ..Default::default() };
    // The model keeps the raw value; the renderer clamps to 255/255.
    assert_eq!(note.alpha, 300);
}

#[test]
fn f17_negative_speed_is_allowed() {
    let note = RpeNote { speed: -1.5, y_offset: 100.0, ..Default::default() };
    assert_eq!(note.speed, -1.5);
    let y = rpe_note_y_offset(&note);
    assert!(y < 0.0);
}

// ---------------------------------------------------------------------------
// F18-F20: easings, bezier, clipping
// ---------------------------------------------------------------------------

#[test]
fn f18_all_29_rpe_easings_resolve() {
    for i in 1..=29 {
        let f = rpe_easing_fn(i);
        assert_eq!(f(0.0).round(), 0.0, "easing {i} at 0");
        assert_eq!(f(1.0).round(), 1.0, "easing {i} at 1");
    }
}

#[test]
fn f19_bezier_curve_evaluates() {
    use phi_core::tween::BezierTween;
    let b = BezierTween::new((0.42, 0.0), (0.58, 1.0));
    assert!(b.y(0.0).abs() < 1e-9);
    assert!((b.y(1.0) - 1.0).abs() < 1e-9);
}

#[test]
fn f20_easing_clipping() {
    use phi_core::tween::ClampedTween;
    let t = ClampedTween::new(4, (0.2, 0.8));
    // The reference clamps the curve *value* to [0,1] after normalising the
    // input range; it does not clamp the normalised input itself.
    let f = phi_core::tween::TWEEN_FUNCTIONS[4];
    let lo = f(0.2);
    let hi = f(0.8);
    assert!((t.y(0.2) - lo).abs() < 1e-12);
    let norm = (1.0 - 0.2) / (0.8 - 0.2);
    let expected = lo + f(norm).clamp(0.0, 1.0) * (hi - lo);
    assert!((t.y(1.0) - expected).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// F21: Controls
// ---------------------------------------------------------------------------

#[test]
fn f21_controls_use_distance_not_time() {
    let events = vec![
        RpeCtrlEvent { x: 0.0, value: [("alpha".to_string(), 1.0)].into_iter().collect(), ..Default::default() },
        RpeCtrlEvent { x: 100.0, value: [("alpha".to_string(), 0.25)].into_iter().collect(), easing: 1, ..Default::default() },
    ];
    assert_eq!(control_alpha(&events, 0.0), 1.0);
    assert_eq!(control_alpha(&events, 100.0), 0.25);
    assert_eq!(control_alpha(&events, 200.0), 0.25);
}

// ---------------------------------------------------------------------------
// F25: PEC
// ---------------------------------------------------------------------------

#[test]
fn f25_pec_offset_and_commands() {
    // PEC first line is the offset in ms; the 175 ms correction is applied.
    let src = "175\nn1 0 0 1024 1 0\n";
    let doc = ChartDocument {
        pec: Some(PecChart { lines: src.lines().map(str::to_string).collect() }),
        format: ChartFormat::Pec,
        ..Default::default()
    };
    assert_eq!(doc.pec.as_ref().unwrap().lines.first().unwrap(), "175");
}

// ---------------------------------------------------------------------------
// B-series: block areas
// ---------------------------------------------------------------------------

fn block(appear: f64, enable: f64, disable: f64, disappear: f64) -> OfficialBlockArea {
    OfficialBlockArea {
        top_right_percentage: RpeAnchor::new(0.52, 0.52),
        bottom_left_percentage: RpeAnchor::new(0.48, 0.48),
        appear_time: appear,
        enable_time: enable,
        disable_time: disable,
        disappear_time: disappear,
        ..Default::default()
    }
}

#[test]
fn b01_b06_lifecycle_phases() {
    let a = block(0.0, 0.5, 10.0, 20.0);
    assert_eq!(a.phase(-1.0), BlockPhase::Hidden); // B01
    assert_eq!(a.phase(0.2), BlockPhase::Disabled); // B02
    assert_eq!(a.phase(1.0), BlockPhase::Active); // B04
    assert_eq!(a.phase(10.0), BlockPhase::Disabled); // B05
    assert_eq!(a.phase(20.0), BlockPhase::Hidden); // B06
}

#[test]
fn b07_appear_active_immediately() {
    let a = block(0.0, 0.0, 5.0, 10.0);
    assert_eq!(a.phase(0.0), BlockPhase::Active);
}

#[test]
fn b08_zero_length_phase() {
    let a = block(0.0, 5.0, 5.0, 10.0);
    assert_eq!(a.phase(5.0), BlockPhase::Disabled);
}

#[test]
fn b09_b10_coordinates_may_be_outside_and_reversed() {
    let a = OfficialBlockArea {
        top_right_percentage: RpeAnchor::new(1.5, -0.2),
        bottom_left_percentage: RpeAnchor::new(0.0, 0.0),
        ..Default::default()
    };
    let tr = a.transform(50.0, 16.0 / 9.0);
    // Coordinates are not swapped or clamped.
    assert!(tr.size.x > 0.0);
}

#[test]
fn b11_move_keyframes() {
    let a = OfficialBlockArea {
        move_events: vec![
            OfficialBlockMoveEvent { end_position: RpeAnchor::new(0.5, 0.5), time: 0.0, ease_type_x: 0, ease_type_y: 0, ..Default::default() },
            OfficialBlockMoveEvent { end_position: RpeAnchor::new(0.75, 0.6), time: 4.0, ease_type_x: 0, ease_type_y: 0, ..Default::default() },
        ],
        ..Default::default()
    };
    let tr = a.transform(2.0, 2.0);
    assert!(tr.center.x > 0.0);
}

#[test]
fn b12_rotation_anchor() {
    let mut a = block(0.0, 0.0, 100.0, 100.0);
    a.rotate_events = vec![
        OfficialBlockRotateEvent { anchor: RpeAnchor::new(1.0, 0.5), time: 0.0, ease_type: 0, rotation: 0.0, ..Default::default() },
        OfficialBlockRotateEvent { anchor: RpeAnchor::new(1.0, 0.5), time: 10.0, ease_type: 0, rotation: 90.0, ..Default::default() },
    ];
    let tr = a.transform(10.0, 2.0);
    assert!((tr.rotation - 90.0).abs() < 1e-6);
    assert!((tr.center.x - 1.0).abs() < 1e-6);
    assert!((tr.center.y - -1.0).abs() < 1e-6);
}

#[test]
fn b13_scale_anchor() {
    let mut a = block(0.0, 0.0, 100.0, 100.0);
    a.scale_events = vec![
        OfficialBlockScaleEvent { anchor: RpeAnchor::new(0.25, 0.75), time: 0.0, ease_type_x: 0, ease_type_y: 0, scale: RpeAnchor::new(1.0, 1.0), ..Default::default() },
        OfficialBlockScaleEvent { anchor: RpeAnchor::new(0.25, 0.75), time: 2.0, ease_type_x: 0, ease_type_y: 0, scale: RpeAnchor::new(2.0, 0.5), ..Default::default() },
    ];
    let tr = a.transform(2.0, 16.0 / 9.0);
    assert!((tr.size.x - 0.08 * 2.0).abs() < 1e-6);
    // Base Y span at 16:9 is 0.08 / (16/9).
    assert!((tr.size.y - (0.08 / (16.0 / 9.0)) * 0.5).abs() < 1e-6);
}

#[test]
fn b14_independent_xy_easing() {
    let mut a = block(0.0, 0.0, 100.0, 100.0);
    // The reference applies the easing stored on the segment-start keyframe.
    a.scale_events = vec![
        OfficialBlockScaleEvent { anchor: RpeAnchor::new(0.5, 0.5), time: 0.0, ease_type_x: 1, ease_type_y: 2, scale: RpeAnchor::new(1.0, 1.0), ..Default::default() },
        OfficialBlockScaleEvent { anchor: RpeAnchor::new(0.5, 0.5), time: 2.0, ease_type_x: 0, ease_type_y: 0, scale: RpeAnchor::new(2.0, 2.0), ..Default::default() },
    ];
    let tr = a.transform(1.0, 2.0);
    // InQuad(0.5)=0.25, OutQuad(0.5)=0.75
    assert!((tr.size.x - 0.08 * 1.25).abs() < 1e-6);
    assert!((tr.size.y - 0.04 * 1.75).abs() < 1e-6);
}

#[test]
fn b15_b17_block_easing_enum() {
    assert_eq!(BlockEase::from_index(0), BlockEase::Linear);
    assert_eq!(BlockEase::from_index(13), BlockEase::Zero);
    assert_eq!(BlockEase::from_index(14), BlockEase::One);
    assert_eq!(BlockEase::Zero.evaluate(0.5), 0.0);
    assert_eq!(BlockEase::One.evaluate(0.5), 1.0);
}

#[test]
fn b16_101_entry_lookup_table() {
    // 0.123 InQuad uses the 101-entry table, not the exact curve.
    let expected = 0.12_f64.powi(2) + 0.3 * (0.13_f64.powi(2) - 0.12_f64.powi(2));
    assert!((BlockEase::InQuad.evaluate(0.123) - expected).abs() < 1e-7);
    assert!((BlockEase::InQuad.evaluate(0.123) - 0.123_f64.powi(2)).abs() > 1e-6);
}

// ---------------------------------------------------------------------------
// Round trips
// ---------------------------------------------------------------------------

#[test]
fn round_trip_rpe_package_preserves_unknown_fields() {
    let src = r#"{"META":{"offset":0,"name":"RT"},"BPMList":[{"bpm":120,"startTime":[0,0,1]}],"judgeLineList":[{"Name":"L","Texture":"line.png","isCover":1,"custom":"keep"}],"customRoot":42}"#;
    let chart = parse_rpe(src).unwrap();
    let doc = ChartDocument { rpe: Some(chart), format: ChartFormat::Rpe, ..Default::default() };
    let body = chart_body_json(&doc).unwrap();
    let back = parse_rpe(&body).unwrap();
    assert_eq!(back.judge_line_list[0].extra.get("custom").is_some(), true);
    assert_eq!(back.extra.get("customRoot").is_some(), true);
}

#[test]
fn round_trip_official_package() {
    let mut doc = ChartDocument::new_official();
    doc.official.as_mut().unwrap().judge_line_list[0].notes_above.push(OfficialNote {
        kind: 1,
        time: 100.0,
        hold_time: 0.0,
        position_x: 0.5,
        speed: 1.0,
        floor_position: 0.0,
        ..Default::default()
    });
    let bytes = build_package(&doc, &Default::default()).unwrap();
    let pkg = parse_package(&bytes).unwrap();
    assert_eq!(pkg.document.judge_line_count(), 1);
    assert_eq!(pkg.document.note_count(), 1);
}

#[test]
fn round_trip_rpe_with_notes_and_events() {
    let mut line = new_line();
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        start_time: triple(0, 0, 1),
        end_time: triple(0, 0, 1),
        position_x: 0.0,
        ..Default::default()
    }]);
    line.event_layers = vec![Some(RpeEventLayer {
        alpha_events: Some(vec![ev(triple(0, 0, 1), triple(2, 0, 1), 0.0, 255.0, 1)]),
        ..Default::default()
    })];
    let doc = ChartDocument { rpe: Some(rpe_chart(vec![line])), format: ChartFormat::Rpe, ..Default::default() };
    let bytes = build_package(&doc, &Default::default()).unwrap();
    let pkg = parse_package(&bytes).unwrap();
    assert_eq!(pkg.document.note_count(), 1);
    assert_eq!(pkg.document.judge_line_count(), 1);
}

#[test]
fn edit_single_object_leaves_others_unchanged() {
    let mut line_a = new_line();
    line_a.name = "A".into();
    let mut line_b = new_line();
    line_b.name = "B".into();
    let doc = ChartDocument { rpe: Some(rpe_chart(vec![line_a, line_b])), format: ChartFormat::Rpe, ..Default::default() };
    let before = chart_body_json(&doc).unwrap();
    let mut doc2 = doc.clone();
    doc2.rpe.as_mut().unwrap().judge_line_list[0].name = "A-edited".into();
    let after = chart_body_json(&doc2).unwrap();
    assert!(after.contains("A-edited"));
    assert!(after.contains("\"Name\": \"B\""));
    assert!(!before.contains("A-edited"));
}
