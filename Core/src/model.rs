//! The editable chart document model.
//!
//! Every format struct carries a `extra` map that preserves fields the editor
//! does not model explicitly. This is what makes round-tripping lossless: parse
//! -> edit -> serialize keeps unknown fields, and editing never silently drops
//! data.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub type ExtraFields = BTreeMap<String, Value>;

/// Supported chart formats. `format` in `info.yml` selects the writer; the
/// container (PEZ/ZIP) is orthogonal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ChartFormat {
    #[default]
    Phigros,
    Rpe,
    Pec,
}

impl ChartFormat {
    pub fn from_name(name: &str) -> Option<ChartFormat> {
        match name.to_ascii_lowercase().as_str() {
            "phigros" | "official" | "pgr" => Some(ChartFormat::Phigros),
            "rpe" => Some(ChartFormat::Rpe),
            "pec" => Some(ChartFormat::Pec),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ChartFormat::Phigros => "phigros",
            ChartFormat::Rpe => "rpe",
            ChartFormat::Pec => "pec",
        }
    }
}

/// `info.yml` metadata for a chart package (section 6.2 of the brief).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploader: Option<i64>,
    #[serde(default = "default_uk")]
    pub name: String,
    #[serde(default = "default_difficulty")]
    pub difficulty: f64,
    #[serde(default = "default_level")]
    pub level: String,
    #[serde(default = "default_uk")]
    pub charter: String,
    #[serde(default = "default_uk")]
    pub composer: String,
    #[serde(default = "default_uk")]
    pub illustrator: String,
    #[serde(default = "default_chart_name")]
    pub chart: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<ChartFormat>,
    #[serde(default = "default_song_name")]
    pub music: String,
    #[serde(default = "default_illustration")]
    pub illustration: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlock_video: Option<String>,
    #[serde(default)]
    pub preview_start: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_end: Option<f64>,
    #[serde(default = "default_aspect_ratio")]
    pub aspect_ratio: f64,
    #[serde(default = "default_background_dim")]
    pub background_dim: f64,
    #[serde(default = "default_line_length")]
    pub line_length: f64,
    #[serde(default)]
    pub offset: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub intro: String,
    #[serde(default)]
    pub hold_partial_cover: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_updated: Option<String>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

impl ChartInfo {
    pub fn new_default() -> Self {
        ChartInfo {
            name: "UK".into(),
            difficulty: 10.0,
            level: "UK Lv.10".into(),
            chart: "chart.json".into(),
            music: "song.mp3".into(),
            illustration: "background.png".into(),
            aspect_ratio: 16.0 / 9.0,
            background_dim: 0.6,
            line_length: 6.0,
            preview_start: 0.0,
            ..Default::default()
        }
    }
}

/// Resource-pack metadata (a different `info.yml` model from ChartInfo).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResPackInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub hit_fx: Vec<u32>,
    #[serde(default)]
    pub hold_atlas: Vec<u32>,
    #[serde(default)]
    pub hold_atlas_mh: Vec<u32>,
    #[serde(default)]
    pub hit_fx_duration: f64,
    #[serde(default)]
    pub hit_fx_scale: f64,
    #[serde(default)]
    pub hit_fx_rotate: bool,
    #[serde(default)]
    pub hit_fx_tinted: bool,
    #[serde(default)]
    pub hide_particles: bool,
    #[serde(default)]
    pub hold_keep_head: bool,
    #[serde(default)]
    pub hold_repeat: bool,
    #[serde(default)]
    pub hold_compact: bool,
    #[serde(default)]
    pub color_perfect: u32,
    #[serde(default)]
    pub color_good: u32,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

// ---------------------------------------------------------------------------
// RPE
// ---------------------------------------------------------------------------

/// RPE chart root (`chart.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeChart {
    #[serde(rename = "META")]
    pub meta: RpeMeta,
    #[serde(rename = "BPMList")]
    pub bpm_list: Vec<RpeBpmItem>,
    #[serde(default)]
    pub judge_line_list: Vec<RpeJudgeLine>,
    /// RPE Next noise areas (separate model from Official block areas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_area_list: Option<Vec<RpeBlockArea>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_area_layers: Option<Vec<RpeNoiseLayer>>,
    // Editor-only aids preserved for round-trip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_time: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge_line_group: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multi_line_string: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multi_scale: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_tags: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xybind: Option<Value>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rpe_version: Option<Value>,
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub charter: String,
    #[serde(default)]
    pub composer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(default)]
    pub illustration: String,
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub offset: i64,
    #[serde(default)]
    pub song: String,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeBpmItem {
    pub bpm: f64,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

/// A beat triple. RPE stores `[b, m, s]`; prpr `extra.json` and Official use
/// numbers. We keep the raw JSON and expose a beat value.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TripleValue {
    Array(Vec<Value>),
    Number(f64),
}

impl Default for TripleValue {
    fn default() -> Self {
        TripleValue::Number(0.0)
    }
}

impl TripleValue {
    pub fn beats(&self) -> f64 {
        match self {
            TripleValue::Array(v) if v.len() >= 3 => {
                let b = v[0].as_f64().unwrap_or(0.0);
                let m = v[1].as_f64().unwrap_or(0.0);
                let s = v[2].as_f64().unwrap_or(1.0);
                if s != 0.0 {
                    b + m / s
                } else {
                    b
                }
            }
            TripleValue::Array(v) => v.first().and_then(|x| x.as_f64()).unwrap_or(0.0),
            TripleValue::Number(n) => *n,
        }
    }
}

impl From<TripleValue> for f64 {
    fn from(t: TripleValue) -> f64 {
        t.beats()
    }
}

impl From<f64> for TripleValue {
    fn from(n: f64) -> Self {
        TripleValue::Number(n)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeJudgeLine {
    #[serde(rename = "Group", default)]
    pub group: i64,
    #[serde(default = "f64_one")]
    pub bpmfactor: f64,
    #[serde(rename = "Name", default = "default_untitled")]
    pub name: String,
    #[serde(rename = "Texture", default = "default_texture")]
    pub texture: String,
    /// Local anchor `[x, y]`.
    #[serde(default = "default_anchor")]
    pub anchor: RpeAnchor,
    #[serde(rename = "father", default, skip_serializing_if = "Option::is_none")]
    pub father: Option<i64>,
    /// Per-line event layers. `null` entries are preserved.
    #[serde(rename = "eventLayers", default)]
    pub event_layers: Vec<Option<RpeEventLayer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extended: Option<RpeExtendedEvents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<RpeNote>>,
    #[serde(rename = "isCover", default = "default_one_u8")]
    pub is_cover: u8,
    #[serde(rename = "zOrder", default)]
    pub z_order: i64,
    #[serde(rename = "attachUI", default, skip_serializing_if = "Option::is_none")]
    pub attach_ui: Option<String>,
    #[serde(rename = "isGif", default)]
    pub is_gif: bool,
    #[serde(default)]
    pub pos_control: Vec<RpeCtrlEvent>,
    #[serde(default)]
    pub size_control: Vec<RpeCtrlEvent>,
    #[serde(default)]
    pub skew_control: Vec<RpeCtrlEvent>,
    #[serde(default)]
    pub y_control: Vec<RpeCtrlEvent>,
    #[serde(default)]
    pub alpha_control: Vec<RpeCtrlEvent>,
    #[serde(rename = "numOfNotes", default, skip_serializing_if = "Option::is_none")]
    pub num_of_notes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_with_father: Option<bool>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RpeAnchor {
    pub x: f64,
    pub y: f64,
}

impl RpeAnchor {
    pub fn new(x: f64, y: f64) -> Self {
        RpeAnchor { x, y }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeEventLayer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_x_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_y_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_events: Option<Vec<RpeSpeedEvent>>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

/// Generic RPE normal event (move/rotate/alpha, and RPE-Next event arrays).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeEvent {
    #[serde(default)]
    pub linkgroup: f64,
    #[serde(default = "f64_zero")]
    pub easing_left: f64,
    #[serde(default = "f64_one")]
    pub easing_right: f64,
    #[serde(default)]
    pub bezier: u8,
    #[serde(default)]
    pub bezier_points: [f64; 4],
    #[serde(default = "default_one_i")]
    pub easing_type: i64,
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeSpeedEvent {
    #[serde(default)]
    pub linkgroup: f64,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    pub start: f64,
    pub end: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeExtendedEvents {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_events: Option<Vec<RpeColorEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_events: Option<Vec<RpeTextEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_x_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_y_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incline_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paint_events: Option<Vec<RpeEvent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_events: Option<Vec<RpeEvent>>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeColorEvent {
    #[serde(default)]
    pub linkgroup: f64,
    #[serde(default = "f64_zero")]
    pub easing_left: f64,
    #[serde(default = "f64_one")]
    pub easing_right: f64,
    #[serde(default)]
    pub bezier: u8,
    #[serde(default)]
    pub bezier_points: [f64; 4],
    #[serde(default)]
    pub easing_type: i64,
    pub start: [u8; 3],
    pub end: [u8; 3],
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeTextEvent {
    #[serde(default)]
    pub linkgroup: f64,
    #[serde(default = "f64_zero")]
    pub easing_left: f64,
    #[serde(default = "f64_one")]
    pub easing_right: f64,
    #[serde(default)]
    pub bezier: u8,
    #[serde(default)]
    pub bezier_points: [f64; 4],
    #[serde(default)]
    pub easing_type: i64,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeCtrlEvent {
    #[serde(default)]
    pub easing: u8,
    pub x: f64,
    #[serde(flatten)]
    pub value: BTreeMap<String, f64>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeNote {
    #[serde(rename = "type", default = "default_one_u8")]
    pub kind: u8,
    #[serde(default = "default_one_u8")]
    pub above: u8,
    #[serde(default = "default_alpha")]
    pub alpha: u16,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(default)]
    pub position_x: f64,
    #[serde(default = "f64_one")]
    pub size: f64,
    #[serde(default = "f64_one")]
    pub speed: f64,
    #[serde(default)]
    pub is_fake: u8,
    #[serde(default = "default_visible_time")]
    pub visible_time: f64,
    #[serde(default = "f64_zero")]
    pub y_offset: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hitsound: Option<String>,
    #[serde(default = "f64_one")]
    pub judge_area: f64,
    /// Colour. Older charts use `tint`, newer use `color`; both are kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<RpeColor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<RpeColor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint_hit_effects: Option<RpeColor>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RpeColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// RPE Next noise area.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeBlockArea {
    #[serde(default)]
    pub bottom_left: RpeAnchor,
    #[serde(default)]
    pub top_right: RpeAnchor,
    #[serde(default)]
    pub appear_time: TripleValue,
    #[serde(default)]
    pub disappear_time: TripleValue,
    #[serde(default)]
    pub is_invert: bool,
    #[serde(default)]
    pub active_intervals: Vec<RpeActivation>,
    #[serde(default)]
    pub move_x_events: Vec<RpeBlockEvent>,
    #[serde(default)]
    pub move_y_events: Vec<RpeBlockEvent>,
    #[serde(default)]
    pub rotate_events: Vec<RpeBlockEvent>,
    #[serde(default)]
    pub scale_x_events: Vec<RpeBlockEvent>,
    #[serde(default)]
    pub scale_y_events: Vec<RpeBlockEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeActivation {
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_flash: Option<Value>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeBlockEvent {
    #[serde(default)]
    pub linkgroup: f64,
    #[serde(default = "f64_zero")]
    pub easing_left: f64,
    #[serde(default = "f64_one")]
    pub easing_right: f64,
    #[serde(default)]
    pub bezier: u8,
    #[serde(default)]
    pub bezier_points: [f64; 4],
    #[serde(default = "default_one_i")]
    pub easing_type: i64,
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<RpeAnchor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform_start: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform_end: Option<f64>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpeNoiseLayer {
    pub id: String,
    #[serde(default)]
    pub skin: String,
    #[serde(default)]
    pub channel: String,
    #[serde(default)]
    pub parameters: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

// ---------------------------------------------------------------------------
// Official / Phigros
// ---------------------------------------------------------------------------

/// Phigros Official chart root.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialChart {
    #[serde(default = "default_three")]
    pub format_version: i64,
    #[serde(default)]
    pub offset: f64,
    #[serde(default)]
    pub judge_line_list: Vec<OfficialJudgeLine>,
    #[serde(default)]
    pub block_area_list: Vec<OfficialBlockArea>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialJudgeLine {
    #[serde(default = "default_120")]
    pub bpm: f64,
    #[serde(rename = "judgeLineDisappearEvents", default)]
    pub disappear_events: Vec<OfficialEvent>,
    #[serde(rename = "judgeLineRotateEvents", default)]
    pub rotate_events: Vec<OfficialEvent>,
    #[serde(rename = "judgeLineMoveEvents", default)]
    pub move_events: Vec<OfficialEvent>,
    #[serde(default)]
    pub speed_events: Vec<OfficialSpeedEvent>,
    #[serde(default)]
    pub notes_above: Vec<OfficialNote>,
    #[serde(default)]
    pub notes_below: Vec<OfficialNote>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialEvent {
    pub start_time: f64,
    pub end_time: f64,
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub start2: f64,
    #[serde(default)]
    pub end2: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialSpeedEvent {
    pub start_time: f64,
    pub end_time: f64,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor_position: Option<f64>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialNote {
    #[serde(rename = "type", default = "default_one_u8")]
    pub kind: u8,
    #[serde(default)]
    pub time: f64,
    #[serde(default)]
    pub hold_time: f64,
    #[serde(default)]
    pub position_x: f64,
    #[serde(default = "f64_one")]
    pub speed: f64,
    #[serde(default)]
    pub floor_position: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

/// Official block area (`blockAreaList`). Times are music seconds.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialBlockArea {
    #[serde(default)]
    pub top_right_percentage: RpeAnchor,
    #[serde(default)]
    pub bottom_left_percentage: RpeAnchor,
    #[serde(default)]
    pub appear_time: f64,
    #[serde(default)]
    pub enable_time: f64,
    #[serde(default)]
    pub disable_time: f64,
    #[serde(default)]
    pub disappear_time: f64,
    #[serde(default)]
    pub is_subtract: bool,
    #[serde(default)]
    pub rotate_events: Vec<OfficialBlockRotateEvent>,
    #[serde(default)]
    pub move_events: Vec<OfficialBlockMoveEvent>,
    #[serde(default)]
    pub scale_events: Vec<OfficialBlockScaleEvent>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialBlockRotateEvent {
    #[serde(default)]
    pub anchor: RpeAnchor,
    pub time: f64,
    #[serde(default = "default_zero_i")]
    pub ease_type: i64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialBlockMoveEvent {
    #[serde(default)]
    pub end_position: RpeAnchor,
    pub time: f64,
    #[serde(default = "default_zero_i")]
    pub ease_type_x: i64,
    #[serde(default = "default_zero_i")]
    pub ease_type_y: i64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialBlockScaleEvent {
    #[serde(default)]
    pub anchor: RpeAnchor,
    pub time: f64,
    #[serde(default = "default_zero_i")]
    pub ease_type_x: i64,
    #[serde(default = "default_zero_i")]
    pub ease_type_y: i64,
    #[serde(default)]
    pub scale: RpeAnchor,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

// ---------------------------------------------------------------------------
// PEC
// ---------------------------------------------------------------------------

/// PEC text chart. The raw lines are kept so an unedited chart round-trips
/// byte-for-byte; edits regenerate canonical lines.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PecChart {
    /// Original source lines, first line is the offset.
    pub lines: Vec<String>,
}

// ---------------------------------------------------------------------------
// prpr extra.json
// ---------------------------------------------------------------------------

/// `extra.json` root.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraChart {
    #[serde(default)]
    pub bpm: ExtraBpm,
    #[serde(default)]
    pub effects: Vec<ExtraEffect>,
    #[serde(default)]
    pub videos: Vec<ExtraVideo>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExtraBpm {
    #[default]
    Default,
    Single(f64),
    List(Vec<ExtraBpmItem>),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraBpmItem {
    #[serde(default)]
    pub time: TripleValue,
    pub bpm: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraEffect {
    #[serde(default)]
    pub start: TripleValue,
    #[serde(default)]
    pub end: TripleValue,
    pub shader: String,
    #[serde(default)]
    pub vars: BTreeMap<String, ExtraVariable>,
    #[serde(default)]
    pub global: bool,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

/// A variable can be a fixed value or a keyframe array.
///
/// `Keyframes` must be tried before `Fixed(Value)`: `Value` matches any JSON
/// value, so listing it first would swallow keyframe arrays.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExtraVariable {
    #[default]
    Default,
    Keyframes(Vec<ExtraKeyframe>),
    Fixed(Value),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraKeyframe {
    #[serde(default = "f64_zero")]
    pub easing_left: f64,
    #[serde(default = "f64_one")]
    pub easing_right: f64,
    #[serde(default)]
    pub easing_type: i64,
    pub start: Value,
    pub end: Value,
    #[serde(default)]
    pub start_time: TripleValue,
    #[serde(default)]
    pub end_time: TripleValue,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraVideo {
    pub path: String,
    #[serde(default)]
    pub time: TripleValue,
    #[serde(default)]
    pub scale: String,
    #[serde(default)]
    pub alpha: ExtraVariable,
    #[serde(default)]
    pub dim: ExtraVariable,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

// ---------------------------------------------------------------------------
// Top-level document
// ---------------------------------------------------------------------------

/// The whole editable project: metadata + exactly one chart body + prpr extras.
#[derive(Clone, Debug, Default)]
pub struct ChartDocument {
    pub info: ChartInfo,
    pub format: ChartFormat,
    pub rpe: Option<RpeChart>,
    pub official: Option<OfficialChart>,
    pub pec: Option<PecChart>,
    pub extra: Option<ExtraChart>,
}

impl ChartDocument {
    pub fn new_rpe() -> Self {
        ChartDocument {
            info: ChartInfo::new_default(),
            format: ChartFormat::Rpe,
            rpe: Some(RpeChart {
                meta: RpeMeta {
                    offset: 0,
                    name: "UK".into(),
                    ..Default::default()
                },
                bpm_list: vec![RpeBpmItem {
                    bpm: 120.0,
                    start_time: TripleValue::Array(vec![Value::from(0), Value::from(0), Value::from(1)]),
                    ..Default::default()
                }],
                judge_line_list: vec![RpeJudgeLine {
                    name: "Untitled".into(),
                    texture: "line.png".into(),
                    anchor: RpeAnchor::new(0.5, 0.5),
                    bpmfactor: 1.0,
                    event_layers: vec![Some(RpeEventLayer {
                        // A new line must be visible: alpha 255 from beat 0.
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
                    is_cover: 1,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            extra: None,
            ..Default::default()
        }
    }

    pub fn new_official() -> Self {
        ChartDocument {
            info: ChartInfo::new_default(),
            format: ChartFormat::Phigros,
            official: Some(OfficialChart {
                format_version: 3,
                offset: 0.0,
                judge_line_list: vec![OfficialJudgeLine {
                    bpm: 120.0,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            extra: None,
            ..Default::default()
        }
    }

    pub fn bpm_list(&self) -> Vec<(f64, f64)> {
        match self.format {
            ChartFormat::Rpe => self
                .rpe
                .as_ref()
                .map(|c| c.bpm_list.iter().map(|b| (b.start_time.beats(), b.bpm)).collect())
                .unwrap_or_default(),
            ChartFormat::Phigros => {
                // Official charts keep a per-line BPM; expose the first populated line.
                let lines = self.official.as_ref().map(|c| c.judge_line_list.as_slice()).unwrap_or(&[]);
                lines
                    .iter()
                    .find(|l| !l.notes_above.is_empty() || !l.notes_below.is_empty())
                    .or_else(|| lines.first())
                    .map(|l| vec![(0.0, l.bpm)])
                    .unwrap_or_default()
            }
            ChartFormat::Pec => vec![(0.0, 120.0)],
        }
    }

    pub fn judge_line_count(&self) -> usize {
        match self.format {
            ChartFormat::Rpe => self.rpe.as_ref().map(|c| c.judge_line_list.len()).unwrap_or(0),
            ChartFormat::Phigros => self.official.as_ref().map(|c| c.judge_line_list.len()).unwrap_or(0),
            ChartFormat::Pec => 0,
        }
    }

    pub fn note_count(&self) -> usize {
        match self.format {
            ChartFormat::Rpe => self
                .rpe
                .as_ref()
                .map(|c| c.judge_line_list.iter().filter_map(|l| l.notes.as_ref()).map(|n| n.len()).sum())
                .unwrap_or(0),
            ChartFormat::Phigros => self
                .official
                .as_ref()
                .map(|c| c.judge_line_list.iter().map(|l| l.notes_above.len() + l.notes_below.len()).sum())
                .unwrap_or(0),
            ChartFormat::Pec => 0,
        }
    }
}

// ---------------------------------------------------------------------------
// serde helpers
// ---------------------------------------------------------------------------

fn f64_zero() -> f64 {
    0.0
}

fn f64_one() -> f64 {
    1.0
}

fn default_one() -> i64 {
    1
}

fn default_three() -> i64 {
    3
}

fn default_one_i() -> i64 {
    1
}

fn default_one_u8() -> u8 {
    1
}

fn default_120() -> f64 {
    120.0
}

fn default_alpha() -> u16 {
    255
}

fn default_visible_time() -> f64 {
    999999.0
}

fn default_uk() -> String {
    "UK".to_string()
}

fn default_level() -> String {
    "UK Lv.10".to_string()
}

fn default_difficulty() -> f64 {
    10.0
}

fn default_chart_name() -> String {
    "chart.json".to_string()
}

fn default_song_name() -> String {
    "song.mp3".to_string()
}

fn default_illustration() -> String {
    "background.png".to_string()
}

fn default_aspect_ratio() -> f64 {
    16.0 / 9.0
}

fn default_background_dim() -> f64 {
    0.6
}

fn default_line_length() -> f64 {
    6.0
}

fn default_untitled() -> String {
    "Untitled".to_string()
}

fn default_texture() -> String {
    "line.png".to_string()
}

fn default_anchor() -> RpeAnchor {
    RpeAnchor { x: 0.5, y: 0.5 }
}

fn default_zero_i() -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triple_value_array_and_number() {
        let a = TripleValue::Array(vec![Value::from(12), Value::from(1), Value::from(4)]);
        assert_eq!(a.beats(), 12.25);
        let n = TripleValue::Number(3.5);
        assert_eq!(n.beats(), 3.5);
    }

    #[test]
    fn default_rpe_document_is_well_formed() {
        let doc = ChartDocument::new_rpe();
        assert_eq!(doc.judge_line_count(), 1);
        assert_eq!(doc.note_count(), 0);
        assert_eq!(doc.bpm_list(), vec![(0.0, 120.0)]);
    }

    #[test]
    fn chart_info_defaults_match_brief() {
        let info = ChartInfo::new_default();
        assert_eq!(info.difficulty, 10.0);
        assert_eq!(info.aspect_ratio, 16.0 / 9.0);
        assert_eq!(info.background_dim, 0.6);
        assert_eq!(info.line_length, 6.0);
    }
}
