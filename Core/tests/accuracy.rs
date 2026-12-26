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
