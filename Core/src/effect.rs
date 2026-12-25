//! prpr extension layer: `extra.json` effects, videos and the BPM map.
//!
//! Shader handling follows the reference runtime exactly:
//!
//! * a built-in effect is selected by its **name** (`"shockwave"`, `"glitch"`, …);
//! * a custom effect is selected by a path starting with `/` and is loaded from
//!   the chart package;
//! * every `uniform <type> <name>; // %<default>%` comment declares an editable
//!   parameter and its default. The text between the percent signs is parsed as
//!   a float, `x,y` pair or `r,g,b,a` quad.
//!
//! The built-in shader sources are embedded so the editor can show, edit and
//! preview them without the original checkout.

use crate::model::*;
use crate::time::BpmList;
use crate::tween::{rpe_easing_fn, RPE_TWEEN_MAP, ClampedTween};
use crate::math::Color;
use anyhow::{bail, Context, Result};
use serde_json::Value;

/// A shader parameter type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniformKind {
    Float,
    Vec2,
    Vec4,
}

impl UniformKind {
    pub fn glsl_name(self) -> &'static str {
        match self {
            UniformKind::Float => "float",
            UniformKind::Vec2 => "vec2",
            UniformKind::Vec4 => "vec4",
        }
    }
}

/// A declared shader parameter with its documented default.
#[derive(Clone, Debug, PartialEq)]
pub struct UniformDecl {
    pub name: String,
    pub kind: UniformKind,
    pub default: UniformValue,
    /// Optional trailing note such as `0..1` or `int 1..64`.
    pub note: Option<String>,
}

/// A concrete uniform value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UniformValue {
    Float(f64),
    Vec2(f64, f64),
    Vec4(f64, f64, f64, f64),
}

impl UniformValue {
    pub fn as_float(self) -> f64 {
        match self {
            UniformValue::Float(v) => v,
            UniformValue::Vec2(x, _) => x,
            UniformValue::Vec4(x, _, _, _) => x,
        }
    }

    pub fn as_color(self) -> Color {
        match self {
            UniformValue::Vec4(r, g, b, a) => Color::new(r, g, b, a),
            UniformValue::Vec2(r, g) => Color::new(r, g, 0.0, 1.0),
            UniformValue::Float(v) => Color::new(v, v, v, 1.0),
        }
    }

    pub fn from_json(v: &Value) -> Option<UniformValue> {
        match v {
            Value::Number(n) => n.as_f64().map(UniformValue::Float),
            Value::Array(a) if a.len() == 2 => Some(UniformValue::Vec2(a[0].as_f64()?, a[1].as_f64()?)),
            Value::Array(a) if a.len() == 4 => {
                Some(UniformValue::Vec4(a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?, a[3].as_f64()?))
            }
            _ => None,
        }
    }
}

/// Names of the ten built-in shaders, in the reference runtime's spelling.
pub const BUILTIN_SHADERS: [&str; 10] = [
    "chromatic",
    "circleBlur",
    "fisheye",
    "glitch",
    "grayscale",
    "noise",
    "pixel",
    "radialBlur",
    "shockwave",
    "vignette",
];

/// Embedded built-in shader sources.
pub fn builtin_shader_source(name: &str) -> Option<&'static str> {
    Some(match name {
        "chromatic" => include_str!("../shaders/chromatic.glsl"),
        "circleBlur" => include_str!("../shaders/circle_blur.glsl"),
        "fisheye" => include_str!("../shaders/fisheye.glsl"),
        "glitch" => include_str!("../shaders/glitch.glsl"),
        "grayscale" => include_str!("../shaders/grayscale.glsl"),
        "noise" => include_str!("../shaders/noise.glsl"),
        "pixel" => include_str!("../shaders/pixel.glsl"),
        "radialBlur" => include_str!("../shaders/radial_blur.glsl"),
        "shockwave" => include_str!("../shaders/shockwave.glsl"),
        "vignette" => include_str!("../shaders/vignette.glsl"),
        _ => return None,
    })
}

/// Human-readable Chinese names for the built-in effects.
pub fn builtin_shader_label(name: &str) -> &'static str {
    match name {
        "chromatic" => "色差",
        "circleBlur" => "圆点模糊",
        "fisheye" => "鱼眼",
        "glitch" => "错误效果",
        "grayscale" => "灰度",
        "noise" => "噪音",
        "pixel" => "像素化",
        "radialBlur" => "放射模糊",
        "shockwave" => "冲击波",
        "vignette" => "边缘虚光照",
        _ => "自定义着色器",
    }
}

/// Parse `uniform <type> <name>; // %<default>%` declarations from GLSL source.
pub fn parse_uniform_decls(source: &str) -> Vec<UniformDecl> {
    let mut out = Vec::new();
    for line in source.lines() {
        let Some(decl) = parse_uniform_line(line) else { continue };
        out.push(decl);
    }
    out
}

fn parse_uniform_line(line: &str) -> Option<UniformDecl> {
    let line = line.trim();
    let rest = line.strip_prefix("uniform")?.trim_start();
    let (kind, rest) = if let Some(r) = rest.strip_prefix("float") {
        (UniformKind::Float, r)
    } else if let Some(r) = rest.strip_prefix("vec2") {
        (UniformKind::Vec2, r)
    } else if let Some(r) = rest.strip_prefix("vec4") {
        (UniformKind::Vec4, r)
    } else {
        return None;
    };
    let rest = rest.trim_start();
    let semi = rest.find(';')?;
    let name = rest[..semi].trim().to_string();
    if name.is_empty() {
        return None;
    }
    // Only annotated uniforms are editable parameters.
    let after = &rest[semi + 1..];
    let comment = after.trim_start().strip_prefix("//")?;
    let comment = comment.trim();
    let body = comment.strip_prefix('%')?;
    let end = body.find('%')?;
    let value = body[..end].trim();
    let note = body[end + 1..].trim();
    let default = match kind {
        UniformKind::Float => UniformValue::Float(value.parse().ok()?),
        UniformKind::Vec2 => {
            let (x, y) = value.split_once(',')?;
            UniformValue::Vec2(x.trim().parse().ok()?, y.trim().parse().ok()?)
        }
        UniformKind::Vec4 => {
            let parts: Vec<&str> = value.split(',').map(str::trim).collect();
            if parts.len() != 4 {
                return None;
            }
            UniformValue::Vec4(
                parts[0].parse().ok()?,
                parts[1].parse().ok()?,
                parts[2].parse().ok()?,
                parts[3].parse().ok()?,
            )
        }
    };
    Some(UniformDecl {
        name,
        kind,
        default,
        note: if note.is_empty() { None } else { Some(note.to_string()) },
    })
}

/// A resolved effect instance ready for evaluation and rendering.
#[derive(Clone, Debug)]
pub struct EffectInstance {
    pub name: String,
    pub shader_source: String,
    pub start: f64,
    pub end: f64,
    pub global: bool,
    pub decls: Vec<UniformDecl>,
    /// Parameter animations; fixed values are represented as one keyframe.
    pub vars: Vec<(String, UniformAnim)>,
}

/// An animatable uniform: a constant or a keyframe track.
#[derive(Clone, Debug, Default)]
pub struct UniformAnim {
    pub keyframes: Vec<(f64, UniformValue, u8, f64, f64)>,
}

impl UniformAnim {
    pub fn fixed(value: UniformValue) -> Self {
        UniformAnim { keyframes: vec![(0.0, value, 1, 0.0, 1.0)] }
    }

    /// Value at `t` (seconds), interpolated with the RPE easing of the
    /// segment-start keyframe.
    pub fn value_at(&self, t: f64) -> Option<UniformValue> {
        if self.keyframes.is_empty() {
            return None;
        }
        let idx = self.keyframes.partition_point(|k| k.0 <= t).saturating_sub(1);
        let (t0, v0, raw, left, right) = self.keyframes[idx];
        if idx + 1 >= self.keyframes.len() {
            return Some(v0);
        }
        let (t1, v1, _, _, _) = self.keyframes[idx + 1];
        let span = (t1 - t0).max(1e-12);
        let p = ((t - t0) / span).clamp(0.0, 1.0);
        let f = if left.abs() < 1e-5 && (right - 1.0).abs() < 1e-5 {
            crate::tween::TWEEN_FUNCTIONS[raw as usize](p)
        } else {
            ClampedTween::new(raw, (left, right)).y(p)
        };
        Some(match (v0, v1) {
            (UniformValue::Float(a), UniformValue::Float(b)) => UniformValue::Float(a + f * (b - a)),
            (UniformValue::Vec2(a, b), UniformValue::Vec2(c, d)) => {
                UniformValue::Vec2(a + f * (c - a), b + f * (d - b))
            }
            (UniformValue::Vec4(a, b, c, d), UniformValue::Vec4(e, g, h, i)) => {
                UniformValue::Vec4(a + f * (e - a), b + f * (g - b), c + f * (h - c), d + f * (i - d))
            }
            (a, _) => a,
        })
    }
}

/// Build a BPM list from the `extra.json` `bpm` field.
pub fn extra_bpm_list(extra: &ExtraChart) -> BpmList {
    match &extra.bpm {
        ExtraBpm::Default => BpmList::new(vec![(0.0, 120.0)]),
        ExtraBpm::Single(bpm) => BpmList::new(vec![(0.0, *bpm)]),
        ExtraBpm::List(items) => BpmList::new(items.iter().map(|i| (i.time.beats(), i.bpm)).collect()),
    }
}

/// Resolve every effect in `extra.json` into a runtime instance.
///
/// `resolve_custom` loads a `/path.glsl` from the package; pass a closure that
/// returns `None` for a missing file to get a typed error.
pub fn resolve_effects(
    extra: &ExtraChart,
    bpm: &BpmList,
    resolve_custom: impl Fn(&str) -> Option<String>,
) -> Result<Vec<EffectInstance>> {
    let mut out = Vec::new();
    for (i, e) in extra.effects.iter().enumerate() {
        let source = if let Some(path) = e.shader.strip_prefix('/') {
            resolve_custom(path).with_context(|| format!("effect {i}: custom shader '{path}' not found in package"))?
        } else {
            builtin_shader_source(&e.shader)
                .with_context(|| format!("effect {i}: unknown built-in shader '{}'", e.shader))?
                .to_string()
        };
        let decls = parse_uniform_decls(&source);
        let mut vars = Vec::new();
        for (name, var) in &e.vars {
            let decl = decls.iter().find(|d| &d.name == name);
            if decl.is_none() {
                bail!("effect {i}: variable '{name}' is not declared by the shader");
            }
            let anim = uniform_anim(var, bpm, decl.map(|d| d.default))?;
            vars.push((name.clone(), anim));
        }
        out.push(EffectInstance {
            name: e.shader.clone(),
            shader_source: source,
            start: bpm.time_beats(e.start.beats()),
            end: bpm.time_beats(e.end.beats()),
            global: e.global,
            decls,
            vars,
        });
    }
    Ok(out)
}

/// Public wrapper used by the snapshot evaluator.
pub fn uniform_anim_pub(var: &ExtraVariable, bpm: &BpmList) -> Result<UniformAnim> {
    uniform_anim(var, bpm, None)
}

fn uniform_anim(var: &ExtraVariable, bpm: &BpmList, default: Option<UniformValue>) -> Result<UniformAnim> {
    match var {
        ExtraVariable::Default => Ok(UniformAnim::fixed(default.unwrap_or(UniformValue::Float(0.0)))),
        ExtraVariable::Fixed(v) => {
            let value = UniformValue::from_json(v).context("fixed variable is not a float/vec2/vec4")?;
            Ok(UniformAnim::fixed(value))
        }
        ExtraVariable::Keyframes(events) => {
            if events.is_empty() {
                return Ok(UniformAnim::fixed(default.unwrap_or(UniformValue::Float(0.0))));
            }
            let mut kfs = Vec::new();
            for e in events {
                let start = UniformValue::from_json(&e.start).context("keyframe start value has the wrong shape")?;
                let end = UniformValue::from_json(&e.end).context("keyframe end value has the wrong shape")?;
                let raw = *RPE_TWEEN_MAP.get(e.easing_type.clamp(0, 29) as usize).unwrap_or(&2);
                let t = bpm.time_beats(e.start_time.beats());
                kfs.push((t, start, raw, e.easing_left, e.easing_right));
                let t_end = bpm.time_beats(e.end_time.beats());
                // The end value becomes the next keyframe's start.
                kfs.push((t_end, end, raw, 0.0, 1.0));
            }
            kfs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            Ok(UniformAnim { keyframes: kfs })
        }
    }
}

impl EffectInstance {
    /// Whether the effect applies at `t`.
    pub fn active_at(&self, t: f64) -> bool {
        t >= self.start && t <= self.end
    }

    /// Progress inside the effect range, `0..=1`.
    pub fn progress_at(&self, t: f64) -> f64 {
        if self.end <= self.start {
            return if t >= self.end { 1.0 } else { 0.0 };
        }
        ((t - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
    }

    /// Resolve every parameter at `t`, falling back to the shader default.
    pub fn uniforms_at(&self, t: f64) -> Vec<(String, UniformValue)> {
        let mut out: Vec<(String, UniformValue)> = self
            .decls
            .iter()
            .map(|d| (d.name.clone(), d.default))
            .collect();
        for (name, anim) in &self.vars {
            if let Some(v) = anim.value_at(t) {
                if let Some(slot) = out.iter_mut().find(|(n, _)| n == name) {
                    slot.1 = v;
                } else {
                    out.push((name.clone(), v));
                }
            }
        }
        out
    }
}

/// Scale mode for a video background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoScale {
    /// Fill the screen and crop the overflow (default).
    CropCenter,
    /// Fit inside the screen without cropping.
    Inside,
    /// Stretch to the whole area.
    Fit,
}

impl VideoScale {
    pub fn parse(s: &str) -> VideoScale {
        match s {
            "inside" => VideoScale::Inside,
            "fit" => VideoScale::Fit,
            _ => VideoScale::CropCenter,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            VideoScale::CropCenter => "cropCenter",
            VideoScale::Inside => "inside",
            VideoScale::Fit => "fit",
        }
    }
}

/// A resolved video background entry.
#[derive(Clone, Debug)]
pub struct VideoInstance {
    pub path: String,
    pub start: f64,
    pub scale: VideoScale,
    pub alpha: UniformAnim,
    pub dim: UniformAnim,
}

/// Resolve `extra.videos`.
pub fn resolve_videos(extra: &ExtraChart, bpm: &BpmList) -> Result<Vec<VideoInstance>> {
    let mut out = Vec::new();
    for (i, v) in extra.videos.iter().enumerate() {
        if v.path.is_empty() {
            bail!("video {i} has an empty path");
        }
        let alpha = uniform_anim(&v.alpha, bpm, Some(UniformValue::Float(1.0)))?;
        let dim = uniform_anim(&v.dim, bpm, Some(UniformValue::Float(0.0)))?;
        out.push(VideoInstance {
            path: v.path.clone(),
            start: bpm.time_beats(v.time.beats()),
            scale: VideoScale::parse(&v.scale),
            alpha,
            dim,
        });
    }
    Ok(out)
}

/// Compare `extra.json` BPM with the chart's own BPM list and report conflicts.
pub fn compare_extra_bpm(extra: &ExtraChart, chart_bpm: &BpmList) -> Vec<String> {
    let e = extra_bpm_list(extra);
    let a = e.points();
    let b = chart_bpm.points();
    if a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| (x.0 - y.0).abs() < 1e-6 && (x.2 - y.2).abs() < 1e-6) {
        return Vec::new();
    }
    vec![format!(
        "extra.json BPM {:?} differs from the chart BPM {:?}",
        a.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>(),
        b.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>()
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn all_ten_builtins_embed_and_declare_defaults() {
        for name in BUILTIN_SHADERS {
            let src = builtin_shader_source(name).unwrap_or_else(|| panic!("{name} missing"));
            let decls = parse_uniform_decls(src);
            assert!(!decls.is_empty(), "{name} declares no editable parameters");
        }
    }

    #[test]
    fn uniform_defaults_match_the_shader_sources() {
        let d = parse_uniform_decls(builtin_shader_source("shockwave").unwrap());
        let get = |n: &str| d.iter().find(|x| x.name == n).unwrap().default;
        assert_eq!(get("progress"), UniformValue::Float(0.2));
        assert_eq!(get("centerX"), UniformValue::Float(0.5));
        assert_eq!(get("width"), UniformValue::Float(0.1));
        assert_eq!(get("distortion"), UniformValue::Float(0.8));
        assert_eq!(get("expand"), UniformValue::Float(10.0));

        let d = parse_uniform_decls(builtin_shader_source("vignette").unwrap());
        assert_eq!(
            d.iter().find(|x| x.name == "color").unwrap().default,
            UniformValue::Vec4(0.0, 0.0, 0.0, 1.0)
        );
        assert_eq!(d.iter().find(|x| x.name == "extend").unwrap().default, UniformValue::Float(0.25));
        assert_eq!(d.iter().find(|x| x.name == "radius").unwrap().default, UniformValue::Float(15.0));
    }

    #[test]
    fn builtin_defaults_differ_from_the_brief_where_the_source_says_so() {
        // Recorded in FORMAT_CONFLICTS.md: the brief lists glitch.power = 0.3
        // and radialBlur.sampleCount = 3, the shipped shader declares 0.03 / 6.
        let g = parse_uniform_decls(builtin_shader_source("glitch").unwrap());
        assert_eq!(g.iter().find(|x| x.name == "power").unwrap().default, UniformValue::Float(0.03));
        let r = parse_uniform_decls(builtin_shader_source("radialBlur").unwrap());
        assert_eq!(r.iter().find(|x| x.name == "sampleCount").unwrap().default, UniformValue::Float(6.0));
    }

    #[test]
    fn custom_shader_parameters_are_discovered() {
        let src = "uniform float factor; // %0.5%\nuniform vec4 tint; // %1.0, 0.5, 0.0, 1.0%\nvoid main(){}";
        let decls = parse_uniform_decls(src);
        assert_eq!(decls.len(), 2);
        assert_eq!(decls[0].kind, UniformKind::Float);
        assert_eq!(decls[1].default, UniformValue::Vec4(1.0, 0.5, 0.0, 1.0));
    }

    #[test]
    fn effect_parameters_evaluate_over_time() {
        let extra: ExtraChart = serde_json::from_value(json!({
            "bpm": [{"time":[0,0,1],"bpm":120}],
            "effects": [{
                "start": [0,0,1], "end": [4,0,1],
                "shader": "shockwave",
                "global": false,
                "vars": {
                    "progress": [
                        {"startTime":[0,0,1],"endTime":[2,0,1],"easingType":1,"start":0.0,"end":1.0},
                        {"startTime":[2,0,1],"endTime":[4,0,1],"easingType":1,"start":1.0,"end":0.0}
                    ]
                }
            }]
        })).unwrap();
        let bpm = extra_bpm_list(&extra);
        let effects = resolve_effects(&extra, &bpm, |_| None).unwrap();
        assert_eq!(effects.len(), 1);
        let e = &effects[0];
        assert!((e.start - 0.0).abs() < 1e-9);
        assert!((e.end - 2.0).abs() < 1e-9);
        let u = |t: f64| e.uniforms_at(t).into_iter().find(|(n, _)| n == "progress").unwrap().1;
        assert!((u(0.0).as_float() - 0.0).abs() < 1e-9);
        assert!((u(0.5).as_float() - 0.5).abs() < 1e-9);
        assert!((u(1.0).as_float() - 1.0).abs() < 1e-9);
        // A parameter with no animation keeps its shader default.
        let cx = e.uniforms_at(0.5).into_iter().find(|(n, _)| n == "centerX").unwrap().1;
        assert_eq!(cx, UniformValue::Float(0.5));
    }

    #[test]
    fn unknown_builtin_and_missing_custom_are_errors() {
        let extra: ExtraChart = serde_json::from_value(json!({
            "bpm": 120,
            "effects": [{"start":[0,0,1],"end":[1,0,1],"shader":"nope"}]
        })).unwrap();
        assert!(resolve_effects(&extra, &extra_bpm_list(&extra), |_| None).is_err());
        let extra: ExtraChart = serde_json::from_value(json!({
            "bpm": 120,
            "effects": [{"start":[0,0,1],"end":[1,0,1],"shader":"/fx/custom.glsl"}]
        })).unwrap();
        assert!(resolve_effects(&extra, &extra_bpm_list(&extra), |_| None).is_err());
        let ok = resolve_effects(&extra, &extra_bpm_list(&extra), |p| {
            (p == "fx/custom.glsl").then(|| "uniform float k; // %1.0%".to_string())
        })
        .unwrap();
        assert_eq!(ok[0].decls.len(), 1);
    }

    #[test]
    fn video_scale_and_animation() {
        let extra: ExtraChart = serde_json::from_value(json!({
            "bpm": 120,
            "videos": [{"path":"bg.mp4","time":[0,0,1],"scale":"inside",
                        "alpha": 1.0, "dim": 0.25}]
        })).unwrap();
        let v = resolve_videos(&extra, &extra_bpm_list(&extra)).unwrap();
        assert_eq!(v[0].scale, VideoScale::Inside);
        assert_eq!(v[0].alpha.value_at(0.0).unwrap(), UniformValue::Float(1.0));
        assert_eq!(v[0].dim.value_at(0.0).unwrap(), UniformValue::Float(0.25));
    }

    #[test]
    fn extra_bpm_conflict_is_reported() {
        let extra: ExtraChart = serde_json::from_value(json!({"bpm":[{"time":[0,0,1],"bpm":200}]})).unwrap();
        let chart = BpmList::new(vec![(0.0, 120.0)]);
        assert!(!compare_extra_bpm(&extra, &chart).is_empty());
        let same = BpmList::new(vec![(0.0, 200.0)]);
        assert!(compare_extra_bpm(&extra, &same).is_empty());
    }
}