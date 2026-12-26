//! Accuracy tests.
//!
//! Every expectation here is derived from the reference implementation
//! (prpr / ReChigros) or from the tutorial formulas recorded in
//! `docs/FORMAT_CONFLICTS.md` and `docs/RUNTIME_BEHAVIOR.md`. They pin the
//! numerical behaviour of the core so a refactor cannot silently change it.
//!
//! The last two tests run over the real charts when `PHI_SAMPLES_DIR` is set.

use phi_core::edit::apply_edit;
use phi_core::export::chart_body_json;
use phi_core::model::*;
use phi_core::parse::{parse_official, parse_package, parse_rpe};
use phi_core::runtime::*;
use phi_core::snapshot::snapshot;
use phi_core::time::{BpmList, OffsetSource};
use phi_core::tween::{rpe_easing_fn, BlockEase};
use serde_json::{json, Value};

fn tv(b: i64, m: i64, s: i64) -> TripleValue {
    TripleValue::Array(vec![json!(b), json!(m), json!(s)])
}

fn ev(start: f64, end: f64, st: f64, en: f64, easing: i64) -> RpeEvent {
    RpeEvent {
        start,
        end,
        start_time: TripleValue::Number(st),
        end_time: TripleValue::Number(en),
        easing_type: easing,
        easing_left: 0.0,
        easing_right: 1.0,
        ..Default::default()
    }
}

/// Minimal RPE document with one judge line, alpha 1, one second of music.
fn rpe_fixture() -> ChartDocument {
    let mut doc = ChartDocument::new_rpe();
    let chart = doc.rpe.as_mut().unwrap();
    chart.bpm_list = vec![RpeBpmItem {
        bpm: 120.0,
        start_time: tv(0, 0, 1),
        ..Default::default()
    }];
    let line = &mut chart.judge_line_list[0];
    line.event_layers = vec![Some(RpeEventLayer {
        alpha_events: Some(vec![ev(255.0, 255.0, 0.0, 1000.0, 1)]),
        speed_events: Some(vec![RpeSpeedEvent {
            start: 1.0,
            end: 1.0,
            start_time: TripleValue::Number(0.0),
            end_time: TripleValue::Number(1000.0),
            ..Default::default()
        }]),
        ..Default::default()
    })];
    line.notes = Some(Vec::new());
    doc
}

// ---------------------------------------------------------------------------
// Easings
// ---------------------------------------------------------------------------

#[test]
fn rpe_easings_match_reference_midpoints() {
    use std::f64::consts::FRAC_1_SQRT_2;
    // Expected value at u = 0.5 for each RPE easing id (1..=29).
    let expected: [(i64, f64); 29] = [
        (1, 0.5),
        (2, FRAC_1_SQRT_2),
        (3, 1.0 - FRAC_1_SQRT_2),
        (4, 0.75),
        (5, 0.25),
        (6, 0.5),
        (7, 0.5),
        (8, 0.875),
        (9, 0.125),
        (10, 0.9375),
        (11, 0.0625),
        (12, 0.5),
        (13, 0.5),
        (14, 0.96875),
        (15, 0.03125),
        (16, 0.96875),
        (17, 0.03125),
        (18, 0.866_025_403_784_438_6),
        (19, 0.133_974_596_215_561_4),
        (20, 1.087_697_5),
        (21, -0.087_697_5),
        (22, 0.5),
        (23, 0.5),
        (24, 1.015_625),
        (25, -0.015_625),
        (26, 0.765_625),
        (27, 0.234_375),
        (28, 0.5),
        (29, 0.5),
    ];
    for (index, want) in expected {
        let got = rpe_easing_fn(index)(0.5);
        assert!(
            (got - want).abs() < 1e-9,
            "RPE easing {index} at 0.5: {got} != {want}"
        );
    }
}

#[test]
fn rpe_easings_hit_their_endpoints() {
    for index in 1..=29 {
        let f = rpe_easing_fn(index);
        // Expo/elastic use an epsilon, so allow a tiny offset.
        assert!(f(0.0).abs() < 1e-2, "easing {index} at 0 = {}", f(0.0));
        assert!((f(1.0) - 1.0).abs() < 1e-2, "easing {index} at 1 = {}", f(1.0));
    }
}

/// The reference block easing (`prpr/core/block.rs::easing_sample`).
fn reference_block_ease(ease: i64, u: f64) -> f64 {
    match ease {
        0 => u,
        1..=12 => {
            let power = (ease - 1) / 3 + 2;
            match (ease - 1) % 3 {
                0 => u.powi(power as i32),
                1 => 1.0 - (1.0 - u).powi(power as i32),
                _ => {
                    if u < 0.5 {
                        (1 << (power - 1)) as f64 * u.powi(power as i32)
                    } else {
                        1.0 - (2.0 - 2.0 * u).powi(power as i32) / 2.0
                    }
                }
            }
        }
        13 => 0.0,
        14 => 1.0,
        _ => u,
    }
}

#[test]
fn block_easings_match_the_reference_formula() {
    for ease in 0..=14 {
        let ours = BlockEase::from_index(ease);
        for i in 0..=100 {
            let u = i as f64 / 100.0;
            let want = reference_block_ease(ease, u);
            let got = ours.sample_exact(u);
            assert!(
                (got - want).abs() < 1e-12,
                "block ease {ease} at {u}: {got} != {want}"
            );
        }
    }
}

#[test]
fn block_easing_uses_the_101_sample_table() {
    let ease = BlockEase::from_index(1); // In Quad
    // On the table grid the result is exact.
    for i in 0..=100 {
        let u = i as f64 / 100.0;
        assert!((ease.evaluate(u) - ease.sample_exact(u)).abs() < 1e-12);
    }
    // Between two samples it interpolates linearly instead of evaluating the
    // curve, which is what the official runtime does.
    let mid = ease.evaluate(0.005);
    let lerp = (ease.sample_exact(0.0) + ease.sample_exact(0.01)) / 2.0;
    let exact = ease.sample_exact(0.005);
    assert!((mid - lerp).abs() < 1e-12, "{mid} != {lerp}");
    assert!((mid - exact).abs() > 1e-9, "table should differ from the curve");
}

// ---------------------------------------------------------------------------
// Time
// ---------------------------------------------------------------------------

#[test]
fn tempo_map_integrates_each_segment() {
    let list = BpmList::new(vec![(0.0, 120.0), (4.0, 180.0), (8.0, 90.0)]);
    let seg1 = 4.0 * 60.0 / 120.0; // 2.0 s
    let seg2 = 4.0 * 60.0 / 180.0; // 1.333 s
    let seg3 = 4.0 * 60.0 / 90.0; // 2.666 s
    assert!(list.beat_to_seconds(0.0).abs() < 1e-12);
    assert!((list.beat_to_seconds(4.0) - seg1).abs() < 1e-12);
    assert!((list.beat_to_seconds(8.0) - (seg1 + seg2)).abs() < 1e-12);
    assert!((list.beat_to_seconds(12.0) - (seg1 + seg2 + seg3)).abs() < 1e-12);
    for beat in [0.0, 0.5, 1.75, 4.0, 6.5, 8.0, 11.25] {
        let seconds = list.beat_to_seconds(beat);
        let back = list.seconds_to_beat(seconds);
        assert!((back - beat).abs() < 1e-9, "{beat} -> {seconds} -> {back}");
    }
    assert!((list.now_bpm(seg1 * 0.5) - 120.0).abs() < 1e-9);
    assert!((list.now_bpm(seg1 + seg2 * 0.5) - 180.0).abs() < 1e-9);
    assert!((list.now_bpm(seg1 + seg2 + seg3 * 0.5) - 90.0).abs() < 1e-9);
}

#[test]
fn offset_units_follow_the_documented_conversion() {
    // RPE META.offset is milliseconds; PEC is milliseconds minus 150 (the
    // reference runtime) or 175 (the tutorial). Official is already seconds.
    let rpe = RpeMeta { offset: 250, ..Default::default() };
    assert!((OffsetSource::RpeMetaMilliseconds.to_chart_seconds(rpe.offset as f64) - 0.25).abs() < 1e-12);

    let official = OfficialChart { offset: 0.75, ..Default::default() };
    assert!((OffsetSource::OfficialSeconds.to_chart_seconds(official.offset) - 0.75).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// Snapshot geometry
// ---------------------------------------------------------------------------

#[test]
fn rpe_note_geometry_matches_the_formulas() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        alpha: 128,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(2.0),
        position_x: 337.5,
        size: 1.0,
        speed: 1.0,
        y_offset: 90.0,
        visible_time: 999999.0,
        ..Default::default()
    }]);

    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    let note = &s.notes[0];
    // x = positionX / (RPE_WIDTH / 2) = 337.5 / 675 = 0.5
    assert!((note.x - 0.5).abs() < 1e-12, "x = {}", note.x);
    // alpha = note.alpha / 255 * line alpha(1.0)
    assert!((note.alpha - 128.0 / 255.0).abs() < 1e-12);
    // floor(2 beats at 120 bpm) = 1 s * SPEED_RATIO; yOffset counts once.
    let expected_y = 1.0 * RPE_SPEED_RATIO + 90.0 * 2.0 / RPE_HEIGHT;
    assert!((note.y - expected_y).abs() < 1e-9, "y = {} != {}", note.y, expected_y);
}

#[test]
fn rpe_hold_end_uses_the_tail_time() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 2,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(4.0),
        position_x: 0.0,
        size: 1.0,
        speed: 1.0,
        visible_time: 999999.0,
        ..Default::default()
    }]);
    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    let note = &s.notes[0];
    assert!(note.is_hold);
    assert!((note.hold_end_time - 2.0).abs() < 1e-9);
    // 2 more beats at 120 bpm = 1 s of floor.
    let expected = 2.0 * RPE_SPEED_RATIO;
    assert!((note.hold_end_y - expected).abs() < 1e-9, "{} != {}", note.hold_end_y, expected);
}

#[test]
fn rpe_note_alpha_respects_visible_time() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(2.0),
        visible_time: 0.5, // becomes visible 0.5 s before its time
        ..Default::default()
    }]);
    // The note is at 2 beats = 1.0 s and becomes visible 0.5 s before that.
    let before = snapshot(&doc, 0.4, 16.0 / 9.0);
    let note = before.notes.iter().find(|n| n.index == 0).unwrap();
    assert!(note.alpha.abs() < 1e-12, "alpha = {}", note.alpha);
    let during = snapshot(&doc, 0.6, 16.0 / 9.0);
    let note = during.notes.iter().find(|n| n.index == 0).unwrap();
    assert!((note.alpha - 1.0).abs() < 1e-12);
    // The default 999999 lead time keeps the note visible from the start.
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(2.0),
        visible_time: 999_999.0,
        ..Default::default()
    }]);
    let early = snapshot(&doc, 0.0, 16.0 / 9.0);
    assert!((early.notes[0].alpha - 1.0).abs() < 1e-12);
}

#[test]
fn fake_notes_are_marked_but_still_rendered() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(1.0),
        end_time: TripleValue::Number(1.0),
        is_fake: 1,
        visible_time: 999999.0,
        ..Default::default()
    }]);
    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    let note = &s.notes[0];
    assert!(note.fake);
    assert!(note.visible);
}

#[test]
fn official_note_and_hold_geometry_matches_the_formulas() {
    let mut doc = ChartDocument::new_official();
    let chart = doc.official.as_mut().unwrap();
    chart.format_version = 3;
    let line = &mut chart.judge_line_list[0];
    line.bpm = 120.0;
    line.move_events = vec![OfficialEvent {
        start_time: 0.0,
        end_time: 1000.0,
        start: 0.75,
        end: 0.75,
        start2: 0.25,
        end2: 0.25,
        ..Default::default()
    }];
    line.speed_events = vec![OfficialSpeedEvent {
        start_time: 0.0,
        end_time: 1000.0,
        value: 1.0,
        ..Default::default()
    }];
    line.notes_above = vec![OfficialNote {
        kind: 1,
        time: 64.0,
        hold_time: 0.0,
        position_x: 0.0,
        speed: 1.0,
        ..Default::default()
    }];
    line.notes_below = vec![OfficialNote {
        kind: 3,
        time: 64.0,
        hold_time: 32.0,
        position_x: 0.0,
        speed: 1.0,
        ..Default::default()
    }];

    let aspect = 16.0 / 9.0;
    let s = snapshot(&doc, 0.0, aspect);
    // Line position: x = -1 + 2*start, y = (-1 + 2*start2) / aspect.
    assert!((s.lines[0].x - 0.5).abs() < 1e-12, "line x = {}", s.lines[0].x);
    assert!((s.lines[0].y - (-0.5 / aspect)).abs() < 1e-12, "line y = {}", s.lines[0].y);

    // 64 ticks at 120 bpm = 1 s; the height integral is divided by HEIGHT_RATIO.
    // World position = line translation + note local position.
    let line_y = -0.5 / aspect;
    let height = 1.0 / HEIGHT_RATIO;
    let above = s.notes.iter().find(|n| n.above).unwrap();
    assert!((above.time - 1.0).abs() < 1e-12);
    assert!((above.x - 0.5).abs() < 1e-12, "note x = {}", above.x);
    assert!((above.y - (line_y + height)).abs() < 1e-12, "note y = {}", above.y);

    let below = s.notes.iter().find(|n| !n.above).unwrap();
    assert!(below.is_hold);
    // Back notes are rotated by 180 degrees but keep their position.
    assert!((below.rotation - 180.0).abs() < 1e-9, "rotation = {}", below.rotation);
    assert!((below.y - (line_y + height)).abs() < 1e-12, "below y = {}", below.y);
    // The tail extends along the note's local +y; a back-side note is flipped
    // by 180 degrees, so its tail goes downward in world space.
    let r = 60.0 / 32.0 / 120.0;
    let hold_length = 32.0 * 1.0 * r / HEIGHT_RATIO;
    let expected_end = line_y + height - hold_length;
    assert!((below.hold_end_y - expected_end).abs() < 1e-9, "hold end = {}", below.hold_end_y);
}

fn ctrl(key: &str, x: f64, value: f64) -> RpeCtrlEvent {
    RpeCtrlEvent {
        easing: 1,
        x,
        value: std::collections::BTreeMap::from([(key.to_string(), value)]),
        ..Default::default()
    }
}

#[test]
fn rpe_move_scales_to_engine_units_and_layers_add() {
    let mut doc = rpe_fixture();
    let chart = doc.rpe.as_mut().unwrap();
    chart.judge_line_list[0].event_layers = vec![
        Some(RpeEventLayer {
            move_x_events: Some(vec![ev(100.0, 100.0, 0.0, 1000.0, 1)]),
            alpha_events: Some(vec![ev(255.0, 255.0, 0.0, 1000.0, 1)]),
            ..Default::default()
        }),
        Some(RpeEventLayer {
            move_x_events: Some(vec![ev(200.0, 200.0, 0.0, 1000.0, 1)]),
            ..Default::default()
        }),
    ];
    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    // 300 units of moveX -> 300 * 2 / 1350 in engine units.
    let expected = 300.0 * 2.0 / RPE_WIDTH;
    assert!((s.lines[0].x - expected).abs() < 1e-12, "x = {}", s.lines[0].x);
    // moveY is scaled by 2 / 900.
    let mut doc = rpe_fixture();
    let chart = doc.rpe.as_mut().unwrap();
    chart.judge_line_list[0].event_layers[0].as_mut().unwrap().move_y_events =
        Some(vec![ev(450.0, 450.0, 0.0, 1000.0, 1)]);
    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    assert!((s.lines[0].y - 1.0).abs() < 1e-12, "y = {}", s.lines[0].y);
}

#[test]
fn rpe_rotation_is_negated_and_layers_add() {
    let mut doc = rpe_fixture();
    let chart = doc.rpe.as_mut().unwrap();
    chart.judge_line_list[0].event_layers = vec![
        Some(RpeEventLayer {
            rotate_events: Some(vec![ev(10.0, 10.0, 0.0, 1000.0, 1)]),
            alpha_events: Some(vec![ev(255.0, 255.0, 0.0, 1000.0, 1)]),
            ..Default::default()
        }),
        Some(RpeEventLayer {
            rotate_events: Some(vec![ev(20.0, 20.0, 0.0, 1000.0, 1)]),
            ..Default::default()
        }),
    ];
    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    // The reference negates stored rotate events: 10 + 20 -> -30 degrees.
    assert!((s.lines[0].rotation - (-30.0)).abs() < 1e-9, "rotation = {}", s.lines[0].rotation);
}

#[test]
fn rpe_controls_scale_the_note_by_distance() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 1,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(2.0),
        position_x: 100.0,
        size: 1.0,
        speed: 1.0,
        visible_time: 999_999.0,
        ..Default::default()
    }]);
    line.alpha_control = vec![ctrl("alpha", 0.0, 0.5)];
    line.size_control = vec![ctrl("size", 0.0, 2.0)];
    line.pos_control = vec![ctrl("pos", 0.0, 0.5)];
    line.y_control = vec![ctrl("y", 0.0, 2.0)];

    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    let note = &s.notes[0];
    let base_x = 100.0 / (RPE_WIDTH / 2.0);
    let base_y = 1.0 * RPE_SPEED_RATIO;
    assert!((note.alpha - 0.5).abs() < 1e-12, "alpha = {}", note.alpha);
    assert!((note.scale_x - 2.0).abs() < 1e-12, "scale_x = {}", note.scale_x);
    assert!((note.x - base_x * 0.5).abs() < 1e-12, "x = {}", note.x);
    assert!((note.y - base_y * 2.0).abs() < 1e-12, "y = {}", note.y);
}

#[test]
fn rpe_controls_are_ignored_for_holds() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![RpeNote {
        kind: 2,
        above: 1,
        alpha: 255,
        start_time: TripleValue::Number(2.0),
        end_time: TripleValue::Number(4.0),
        position_x: 100.0,
        size: 1.0,
        speed: 1.0,
        visible_time: 999_999.0,
        ..Default::default()
    }]);
    line.alpha_control = vec![ctrl("alpha", 0.0, 0.5)];
    line.size_control = vec![ctrl("size", 0.0, 2.0)];
    line.pos_control = vec![ctrl("pos", 0.0, 0.5)];
    line.y_control = vec![ctrl("y", 0.0, 2.0)];

    let s = snapshot(&doc, 0.0, 16.0 / 9.0);
    let note = &s.notes[0];
    // Hold is excluded from size/pos/y controls, but alpha still applies.
    assert!((note.alpha - 0.5).abs() < 1e-12, "alpha = {}", note.alpha);
    assert!((note.scale_x - 1.0).abs() < 1e-12, "scale_x = {}", note.scale_x);
    assert!((note.x - 100.0 / (RPE_WIDTH / 2.0)).abs() < 1e-12, "x = {}", note.x);
}

// ---------------------------------------------------------------------------
// Parsing / serialisation
// ---------------------------------------------------------------------------

#[test]
fn unknown_fields_survive_at_every_level() {
    let source = json!({
        "formatVersion": 3,
        "offset": 0.0,
        "judgeLineList": [{
            "bpm": 120.0,
            "notesAbove": [],
            "notesBelow": [],
            "speedEvents": [],
            "judgeLineMoveEvents": [],
            "judgeLineRotateEvents": [],
            "judgeLineDisappearEvents": [],
            "unknownLineField": 7
        }],
        "unknownRoot": "x",
        "blockAreaList": []
    })
    .to_string();
    let chart = parse_official(&source).unwrap();
    let doc = ChartDocument {
        official: Some(chart),
        format: ChartFormat::Phigros,
        ..Default::default()
    };
    let body = chart_body_json(&doc).unwrap();
    let value: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(value["unknownRoot"], "x");
    assert_eq!(value["judgeLineList"][0]["unknownLineField"], 7);
}

#[test]
fn info_yml_takes_precedence_over_info_txt() {
    use phi_core::export::build_package;
    let mut doc = ChartDocument::new_rpe();
    doc.info.name = "From yml".into();
    let info_txt = "Name: From txt\nSong: x\nPicture: p.png\nChart: chart.json\nLevel: Lv.1\nComposer: y\nIllustrator: z\nCharter: w\n";
    let resources = std::collections::BTreeMap::from([(
        "info.txt".to_string(),
        info_txt.as_bytes().to_vec(),
    )]);
    let bytes = build_package(&doc, &resources).unwrap();
    let parsed = parse_package(&bytes).unwrap();
    assert_eq!(parsed.document.info.name, "From yml");
}

/// Build a ZIP from in-memory entries (the same writer the exporter uses).
fn zip_bytes(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    use std::io::Write;
    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buffer);
        let options = zip::write::FileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in entries {
            zip.start_file(name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }
    buffer.into_inner()
}

#[test]
fn rich_rpe_chart_round_trips_every_field() {
    let mut chart = RpeChart {
        meta: RpeMeta {
            rpe_version: Some(json!("1.6.1")),
            name: "Test".into(),
            offset: 250,
            background: "bg.png".into(),
            charter: "charter".into(),
            composer: "composer".into(),
            illustration: "ill.png".into(),
            level: "Lv.10".into(),
            song: "song.ogg".into(),
            ..Default::default()
        },
        bpm_list: vec![
            RpeBpmItem { bpm: 120.0, start_time: tv(0, 0, 1), ..Default::default() },
            RpeBpmItem { bpm: 180.0, start_time: tv(4, 0, 1), ..Default::default() },
        ],
        ..Default::default()
    };
    chart.judge_line_list = vec![RpeJudgeLine {
        group: 1,
        name: "Line".into(),
        texture: "line.png".into(),
        anchor: RpeAnchor::new(0.5, 0.25),
        father: Some(-1),
        event_layers: vec![
            Some(RpeEventLayer {
                move_x_events: Some(vec![RpeEvent {
                    bezier: 1,
                    bezier_points: [0.1, 0.2, 0.3, 0.4],
                    easing_left: 0.1,
                    easing_right: 0.9,
                    start: 0.0,
                    end: 100.0,
                    start_time: tv(0, 0, 1),
                    end_time: tv(1, 0, 1),
                    ..Default::default()
                }]),
                move_y_events: Some(vec![ev(10.0, 20.0, 0.0, 1.0, 3)]),
                rotate_events: Some(vec![ev(0.0, 45.0, 0.0, 2.0, 2)]),
                alpha_events: Some(vec![ev(255.0, 128.0, 0.0, 4.0, 1)]),
                speed_events: Some(vec![RpeSpeedEvent {
                    start: 1.0,
                    end: 2.0,
                    start_time: TripleValue::Number(0.0),
                    end_time: TripleValue::Number(4.0),
                    ..Default::default()
                }]),
                ..Default::default()
            }),
            None,
        ],
        extended: Some(RpeExtendedEvents {
            color_events: Some(vec![RpeColorEvent {
                start: [255, 0, 0],
                end: [0, 255, 0],
                start_time: tv(0, 0, 1),
                end_time: tv(1, 0, 1),
                ..Default::default()
            }]),
            text_events: Some(vec![RpeTextEvent {
                start: "A".into(),
                end: "B".into(),
                start_time: tv(0, 0, 1),
                end_time: tv(2, 0, 1),
                ..Default::default()
            }]),
            scale_x_events: Some(vec![ev(1.0, 2.0, 0.0, 4.0, 1)]),
            scale_y_events: Some(vec![ev(1.0, 0.5, 0.0, 4.0, 1)]),
            incline_events: Some(vec![ev(0.0, 15.0, 0.0, 4.0, 1)]),
            gif_events: Some(vec![ev(0.0, 1.0, 0.0, 4.0, 1)]),
            paint_events: Some(vec![ev(0.0, 1.0, 0.0, 4.0, 1)]),
            ..Default::default()
        }),
        notes: Some(vec![
            RpeNote {
                kind: 1,
                above: 1,
                alpha: 200,
                start_time: tv(1, 0, 1),
                end_time: tv(1, 0, 1),
                position_x: 100.0,
                size: 1.2,
                speed: 2.0,
                is_fake: 1,
                visible_time: 3.0,
                y_offset: 50.0,
                hitsound: Some("hit.ogg".into()),
                judge_area: 1.5,
                tint: Some(RpeColor { r: 255, g: 0, b: 0 }),
                color: Some(RpeColor { r: 0, g: 255, b: 0 }),
                tint_hit_effects: Some(RpeColor { r: 0, g: 0, b: 255 }),
                ..Default::default()
            },
            RpeNote {
                kind: 2,
                above: 0,
                start_time: tv(2, 0, 1),
                end_time: tv(3, 0, 1),
                position_x: -50.0,
                ..Default::default()
            },
            RpeNote { kind: 3, ..Default::default() },
            RpeNote { kind: 4, ..Default::default() },
        ]),
        pos_control: vec![ctrl("pos", 0.0, 1.0), ctrl("pos", 100.0, 0.5)],
        size_control: vec![ctrl("size", 0.0, 1.0)],
        y_control: vec![ctrl("y", 0.0, 2.0)],
        skew_control: vec![ctrl("skew", 0.0, 10.0)],
        alpha_control: vec![ctrl("alpha", 0.0, 1.0)],
        num_of_notes: Some(4),
        rotate_with_father: Some(true),
        ..Default::default()
    }];

    let doc = ChartDocument {
        rpe: Some(chart.clone()),
        format: ChartFormat::Rpe,
        ..Default::default()
    };
    let body = chart_body_json(&doc).unwrap();
    let parsed = parse_rpe(&body).unwrap();
    let before = serde_json::to_value(&chart).unwrap();
    let after = serde_json::to_value(&parsed).unwrap();
    assert_eq!(before, after, "rich RPE chart lost data on export/import");
}

#[test]
fn rich_official_chart_round_trips_every_field() {
    let chart = OfficialChart {
        format_version: 3,
        offset: 0.5,
        judge_line_list: vec![OfficialJudgeLine {
            bpm: 150.0,
            disappear_events: vec![OfficialEvent { start_time: 0.0, end_time: 100.0, start: 1.0, end: 0.0, ..Default::default() }],
            rotate_events: vec![OfficialEvent { start_time: 0.0, end_time: 100.0, start: 0.0, end: 90.0, ..Default::default() }],
            move_events: vec![OfficialEvent { start_time: 0.0, end_time: 100.0, start: 0.25, end: 0.75, start2: 0.1, end2: 0.9, ..Default::default() }],
            speed_events: vec![OfficialSpeedEvent { start_time: 0.0, end_time: 100.0, value: 1.5, floor_position: Some(2.0), ..Default::default() }],
            notes_above: vec![OfficialNote { kind: 1, time: 10.0, hold_time: 0.0, position_x: 3.0, speed: 1.0, floor_position: 0.0, ..Default::default() }],
            notes_below: vec![OfficialNote { kind: 3, time: 20.0, hold_time: 10.0, position_x: -3.0, speed: 2.0, floor_position: 1.0, ..Default::default() }],
            ..Default::default()
        }],
        block_area_list: vec![OfficialBlockArea {
            top_right_percentage: RpeAnchor::new(0.75, 0.25),
            bottom_left_percentage: RpeAnchor::new(0.25, 0.75),
            appear_time: 1.0,
            enable_time: 2.0,
            disable_time: 3.0,
            disappear_time: 4.0,
            is_subtract: true,
            rotate_events: vec![OfficialBlockRotateEvent { anchor: RpeAnchor::new(0.5, 0.5), time: 1.0, ease_type: 2, rotation: 45.0, ..Default::default() }],
            move_events: vec![OfficialBlockMoveEvent { end_position: RpeAnchor::new(0.6, 0.4), time: 2.0, ease_type_x: 3, ease_type_y: 4, ..Default::default() }],
            scale_events: vec![OfficialBlockScaleEvent { anchor: RpeAnchor::new(0.5, 0.5), time: 3.0, ease_type_x: 5, ease_type_y: 6, scale: RpeAnchor::new(2.0, 0.5), ..Default::default() }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let doc = ChartDocument {
        official: Some(chart.clone()),
        format: ChartFormat::Phigros,
        ..Default::default()
    };
    let body = chart_body_json(&doc).unwrap();
    let parsed = parse_official(&body).unwrap();
    assert_eq!(
        serde_json::to_value(&chart).unwrap(),
        serde_json::to_value(&parsed).unwrap(),
        "rich Official chart lost data on export/import"
    );
}

#[test]
fn chart_info_round_trips_through_info_yml() {
    use phi_core::export::info_yml;
    use phi_core::parse::parse_info_yml;
    let mut info = ChartInfo::default();
    info.name = "Song".into();
    info.difficulty = 15.5;
    info.level = "IN Lv.15".into();
    info.charter = "Charter".into();
    info.composer = "Composer".into();
    info.illustrator = "Illustrator".into();
    info.chart = "chart.json".into();
    info.music = "music.ogg".into();
    info.illustration = "ill.png".into();
    info.unlock_video = Some("unlock.mp4".into());
    info.preview_start = 12.5;
    info.preview_end = Some(30.0);
    info.aspect_ratio = 1.6;
    info.background_dim = 0.7;
    info.line_length = 7.5;
    info.offset = -0.25;
    info.tip = Some("tip".into());
    info.tags = vec!["a".into(), "b".into()];
    info.intro = "intro".into();
    info.hold_partial_cover = true;

    let doc = ChartDocument {
        info: info.clone(),
        rpe: Some(ChartDocument::new_rpe().rpe.unwrap()),
        format: ChartFormat::Rpe,
        ..Default::default()
    };
    let text = info_yml(&doc).unwrap();
    let parsed = parse_info_yml(text.as_bytes()).unwrap();
    assert_eq!(parsed.name, info.name);
    assert!((parsed.difficulty - info.difficulty).abs() < 1e-9);
    assert_eq!(parsed.level, info.level);
    assert_eq!(parsed.charter, info.charter);
    assert_eq!(parsed.composer, info.composer);
    assert_eq!(parsed.illustrator, info.illustrator);
    assert_eq!(parsed.chart, info.chart);
    assert_eq!(parsed.music, info.music);
    assert_eq!(parsed.illustration, info.illustration);
    assert_eq!(parsed.unlock_video, info.unlock_video);
    assert!((parsed.preview_start - info.preview_start).abs() < 1e-9);
    assert_eq!(parsed.preview_end, info.preview_end);
    assert!((parsed.aspect_ratio - info.aspect_ratio).abs() < 1e-9);
    assert!((parsed.background_dim - info.background_dim).abs() < 1e-9);
    assert!((parsed.line_length - info.line_length).abs() < 1e-9);
    assert!((parsed.offset - info.offset).abs() < 1e-9);
    assert_eq!(parsed.tip, info.tip);
    assert_eq!(parsed.tags, info.tags);
    assert_eq!(parsed.intro, info.intro);
    assert_eq!(parsed.hold_partial_cover, info.hold_partial_cover);
}

#[test]
fn check_flags_duplicates_bad_bpm_and_hold_order() {
    use phi_core::check::check;
    let mut doc = rpe_fixture();
    let chart = doc.rpe.as_mut().unwrap();
    chart.bpm_list.push(RpeBpmItem { bpm: 0.0, start_time: tv(8, 0, 1), ..Default::default() });
    let line = &mut chart.judge_line_list[0];
    line.notes = Some(vec![
        RpeNote {
            kind: 1,
            start_time: TripleValue::Number(2.0),
            end_time: TripleValue::Number(2.0),
            visible_time: 999_999.0,
            ..Default::default()
        },
        RpeNote {
            kind: 1,
            start_time: TripleValue::Number(2.0),
            end_time: TripleValue::Number(2.0),
            visible_time: 999_999.0,
            ..Default::default()
        },
        RpeNote {
            kind: 2,
            start_time: TripleValue::Number(4.0),
            end_time: TripleValue::Number(3.0),
            visible_time: 999_999.0,
            ..Default::default()
        },
    ]);
    let findings = check(&doc);
    let codes: Vec<&str> = findings.iter().map(|f| f.code.as_str()).collect();
    assert!(codes.contains(&"bad-bpm"), "codes = {codes:?}");
    assert!(codes.contains(&"duplicate-note"), "codes = {codes:?}");
    assert!(codes.contains(&"bad-hold"), "codes = {codes:?}");
}

#[test]
fn rpe_next_block_uses_canvas_unit_and_interval_phases() {
    use phi_core::runtime::BlockPhase;
    let mut b = RpeBlockArea {
        bottom_left: RpeAnchor::new(-120.0, -60.0),
        top_right: RpeAnchor::new(120.0, 60.0),
        appear_time: tv(0, 0, 1),
        disappear_time: tv(16, 0, 1),
        ..Default::default()
    };
    b.active_intervals = vec![
        RpeActivation { start_time: tv(0, 0, 1), end_time: tv(3, 0, 1), ready_flash: None, ..Default::default() },
        RpeActivation { start_time: tv(5, 0, 1), end_time: tv(7, 0, 1), ready_flash: None, ..Default::default() },
    ];
    let bpm = BpmList::new(vec![(0.0, 120.0), (4.0, 60.0)]);
    for aspect in [1.0, 1.5, 16.0 / 9.0, 9.0 / 16.0] {
        let tr = b.transform_at(&bpm, 0.0, aspect);
        let unit = 2.0 / 1350.0f64.min(900.0 * aspect);
        assert!((tr.size.x - 240.0 * unit).abs() < 1e-9, "aspect {aspect}: {}", tr.size.x);
        assert!((tr.size.y - 120.0 * unit).abs() < 1e-9, "aspect {aspect}: {}", tr.size.y);
    }
    // 120 BPM for beats 0..4 (2 s), then 60 BPM. Interval 1 = [0, 1.5] s,
    // interval 2 = [3, 5] s, disappear = 14 s.
    assert_eq!(b.phase_at(&bpm, 0.5), BlockPhase::Active);
    assert_eq!(b.phase_at(&bpm, 2.0), BlockPhase::Disabled);
    assert_eq!(b.phase_at(&bpm, 2.5), BlockPhase::Disabled);
    assert_eq!(b.phase_at(&bpm, 6.0), BlockPhase::Disabled);
    assert_eq!(b.phase_at(&bpm, 14.5), BlockPhase::Hidden);
}

#[test]
fn rpe_next_block_moves_and_rotates_clockwise() {
    let mut b = RpeBlockArea {
        bottom_left: RpeAnchor::new(-120.0, -60.0),
        top_right: RpeAnchor::new(120.0, 60.0),
        appear_time: tv(0, 0, 1),
        disappear_time: tv(16, 0, 1),
        ..Default::default()
    };
    b.move_x_events = vec![RpeBlockEvent {
        start: 10.0,
        end: 50.0,
        start_time: tv(0, 0, 1),
        end_time: tv(2, 0, 1),
        easing_type: 1,
        ..Default::default()
    }];
    let bpm = BpmList::new(vec![(0.0, 120.0)]);
    let unit = 2.0 / 1350.0;
    assert!((b.transform_at(&bpm, 0.0, 1.5).center.x - 10.0 * unit).abs() < 1e-9);
    assert!((b.transform_at(&bpm, 0.5, 1.5).center.x - 30.0 * unit).abs() < 1e-9);
    assert!((b.transform_at(&bpm, 1.0, 1.5).center.x - 50.0 * unit).abs() < 1e-9);
    // A 90 degree RPE rotation is clockwise: -90 in chart space.
    b.rotate_events = vec![RpeBlockEvent {
        start: 0.0,
        end: 90.0,
        start_time: tv(0, 0, 1),
        end_time: tv(2, 0, 1),
        easing_type: 1,
        ..Default::default()
    }];
    assert!((b.transform_at(&bpm, 1.0, 1.5).rotation + 90.0).abs() < 1e-9);
}

#[test]
fn block_touch_blocking_uses_even_odd_with_inset() {
    use phi_core::runtime::{block_touch_blocked, BlockTouchShape, BlockTransform};
    use phi_core::math::Vec2;
    let aspect = 16.0 / 9.0;
    let tr = BlockTransform { center: Vec2::new(0.0, 0.0), size: Vec2::new(0.6, 0.6), rotation: 0.0 };
    let normal = BlockTouchShape::new(tr, false, aspect);
    let subtract = BlockTouchShape::new(tr, true, aspect);
    // A point is blocked only when it is inside BOTH the full rect and the
    // inset rect (the reference's even-odd test).
    assert!(block_touch_blocked(&[normal], Vec2::new(0.0, 0.0)));
    assert!(!block_touch_blocked(&[normal], Vec2::new(0.29, 0.0)));
    assert!(!block_touch_blocked(&[normal], Vec2::new(0.4, 0.0)));
    // A subtract block cancels a normal one.
    assert!(!block_touch_blocked(&[normal, subtract], Vec2::new(0.0, 0.0)));
}

#[test]
fn rpe_parser_rejects_malformed_json() {
    assert!(parse_rpe("{not json").is_err());
    assert!(parse_rpe("[]").is_err());
}

// ---------------------------------------------------------------------------
// Editing
// ---------------------------------------------------------------------------

#[test]
fn edit_commands_validate_their_input() {
    let mut doc = ChartDocument::new_rpe();
    let before = chart_body_json(&doc).unwrap();

    // Out-of-range line.
    assert!(apply_edit(&mut doc, &json!({"cmd":"set_line","index":99,"field":"name","value":"x"})).is_err());
    // Unknown field must not be silently dropped.
    assert!(apply_edit(&mut doc, &json!({"cmd":"set_line","index":0,"field":"nope","value":1})).is_err());
    // Unknown command.
    assert!(apply_edit(&mut doc, &json!({"cmd":"frobnicate"})).is_err());
    // Out-of-range note.
    assert!(apply_edit(&mut doc, &json!({"cmd":"delete_note","line":0,"index":42})).is_err());

    // Nothing above may have changed the document.
    assert_eq!(before, chart_body_json(&doc).unwrap());
}

#[test]
fn editing_one_note_leaves_the_rest_byte_identical() {
    let mut doc = rpe_fixture();
    let line = &mut doc.rpe.as_mut().unwrap().judge_line_list[0];
    line.notes = Some(vec![
        RpeNote { kind: 1, start_time: TripleValue::Number(1.0), end_time: TripleValue::Number(1.0), position_x: 0.0, visible_time: 999999.0, ..Default::default() },
        RpeNote { kind: 1, start_time: TripleValue::Number(2.0), end_time: TripleValue::Number(2.0), position_x: 100.0, visible_time: 999999.0, ..Default::default() },
    ]);
    let before = chart_body_json(&doc).unwrap();
    apply_edit(
        &mut doc,
        &json!({"cmd":"set_note","line":0,"index":1,"field":"positionX","value":250.0}),
    )
    .unwrap();
    let after = chart_body_json(&doc).unwrap();
    let b: Value = serde_json::from_str(&before).unwrap();
    let a: Value = serde_json::from_str(&after).unwrap();
    // The untouched note is identical.
    assert_eq!(a["judgeLineList"][0]["notes"][0], b["judgeLineList"][0]["notes"][0]);
    // Only positionX changed on the edited note.
    let mut edited_before = b["judgeLineList"][0]["notes"][1].clone();
    edited_before["positionX"] = json!(250.0);
    assert_eq!(a["judgeLineList"][0]["notes"][1], edited_before);
}

// ---------------------------------------------------------------------------
// Real samples
// ---------------------------------------------------------------------------

fn samples() -> Vec<std::path::PathBuf> {
    let Some(root) = std::env::var_os("PHI_SAMPLES_DIR").map(std::path::PathBuf::from) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        const SKIP: &[&str] = &[
            "Phi-TKC", "Phi-TKC-render-lib", "ReChigros", "work", "Phi-Editor", "target",
            ".ios-verify", ".git", "node_modules", "third_party", "build",
        ];
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if SKIP.contains(&name) {
                        continue;
                    }
                }
                walk(&path, out);
            } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if ext.eq_ignore_ascii_case("pez")
                    || (ext.eq_ignore_ascii_case("zip")
                        && path.components().any(|c| c.as_os_str() == "output"))
                {
                    out.push(path);
                }
            }
        }
    }
    walk(&root, &mut out);
    out
}

#[test]
fn real_samples_produce_sane_snapshots() {
    let files = samples();
    if files.is_empty() {
        eprintln!("PHI_SAMPLES_DIR not set; skipping");
        return;
    }
    let mut checked = 0;
    for path in files {
        let bytes = std::fs::read(&path).unwrap();
        let package = parse_package(&bytes).unwrap();
        let doc = &package.document;
        // Sample across a fixed 0..120 s range; charts are longer than that,
        // but this covers events, notes and blocks throughout.
        for step in 0..=20 {
            let time = 6.0 * step as f64;
            let snap = snapshot(doc, time, 16.0 / 9.0);
            assert!(snap.time.is_finite());
            for note in &snap.notes {
                for (name, value) in [
                    ("x", note.x),
                    ("y", note.y),
                    ("alpha", note.alpha),
                    ("rotation", note.rotation),
                    ("scaleX", note.scale_x),
                    ("scaleY", note.scale_y),
                    ("holdEndY", note.hold_end_y),
                ] {
                    assert!(
                        value.is_finite(),
                        "{}: note {} {} = {}",
                        path.display(),
                        note.index,
                        name,
                        value
                    );
                }
                assert!(
                    (-0.01..=1.01).contains(&note.alpha),
                    "{}: alpha {} out of range",
                    path.display(),
                    note.alpha
                );
                // Chart space is unbounded: a large speed event combined with
                // a rotated line can throw a note arbitrarily far off-screen,
                // so only finiteness and the alpha range are required.
            }
            for line in &snap.lines {
                assert!(line.x.is_finite() && line.y.is_finite());
                assert!((-0.01..=1.01).contains(&line.alpha), "{}: line alpha {}", path.display(), line.alpha);
            }
            for block in &snap.blocks {
                assert!(block.alpha.is_finite() && (-0.01..=1.01).contains(&block.alpha));
                assert!(block.half_x.is_finite() && block.half_y.is_finite());
            }
            for effect in &snap.effects {
                for uniform in &effect.uniforms {
                    for value in &uniform.values {
                        assert!(value.is_finite(), "{}: uniform {}", path.display(), uniform.name);
                    }
                }
            }
        }
        checked += 1;
    }
    eprintln!("checked {checked} samples");
    assert!(checked > 0);
}

#[test]
fn real_samples_serialise_idempotently() {
    let files = samples();
    if files.is_empty() {
        eprintln!("PHI_SAMPLES_DIR not set; skipping");
        return;
    }
    for path in files {
        let bytes = std::fs::read(&path).unwrap();
        let first = parse_package(&bytes).unwrap();
        let body1 = chart_body_json(&first.document).unwrap();
        // Parse the body again and re-serialise: the two bodies must match.
        let reparsed = if let Ok(chart) = parse_rpe(&body1) {
            ChartDocument {
                rpe: Some(chart),
                format: ChartFormat::Rpe,
                ..Default::default()
            }
        } else if let Ok(chart) = parse_official(&body1) {
            ChartDocument {
                official: Some(chart),
                format: ChartFormat::Phigros,
                ..Default::default()
            }
        } else {
            panic!("{}: body is neither RPE nor Official", path.display())
        };
        let body2 = chart_body_json(&reparsed).unwrap();
        assert_eq!(body1, body2, "{} is not idempotent", path.display());
    }
}
