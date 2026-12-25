//! Container and format parsing.
//!
//! A chart package is a ZIP archive (`.pez` and `.zip` are both ZIP). The
//! editor never trusts the file extension: it reads the archive, looks for
//! `info.yml`/`info.txt` metadata and then identifies the chart body by content.
//!
//! Parsing is lossless at the document level: every model struct keeps an
//! `extra` map so unknown fields survive an edit/export round trip.

use crate::model::*;
use crate::time::{BpmList, Triple};
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::collections::BTreeMap;

/// A parsed chart package: the archive entries plus the resolved document.
#[derive(Clone, Debug)]
pub struct ChartPackage {
    pub entries: BTreeMap<String, Vec<u8>>,
    pub document: ChartDocument,
    /// Raw chart body source, kept for byte-faithful re-export when untouched.
    pub chart_source: String,
    pub chart_entry: String,
    /// Container diagnostics (nested directories, missing metadata, ...).
    pub diagnostics: Vec<String>,
}

/// Open a chart package from raw archive bytes.
pub fn parse_package(bytes: &[u8]) -> Result<ChartPackage> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .context("chart package is not a readable ZIP archive")?;
    let mut entries = BTreeMap::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        let name = f.name().to_string();
        // Skip directory entries and the first directory prefix.
        if name.ends_with('/') {
            continue;
        }
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut buf)?;
        entries.insert(name.clone(), buf);
    }
    parse_entries(entries)
}

/// Parse an already-extracted entry map (used by tests and the app).
pub fn parse_entries(entries: BTreeMap<String, Vec<u8>>) -> Result<ChartPackage> {
    let mut diagnostics = Vec::new();

    // 1. Metadata: prefer info.yml, fall back to info.txt.
    let info = if let Some(bytes) = entries.get("info.yml") {
        parse_info_yml(bytes)?
    } else if let Some(bytes) = entries.get("info.txt") {
        parse_info_txt(bytes)?
    } else {
        diagnostics.push("no info.yml or info.txt found in package".to_string());
        ChartInfo::new_default()
    };

    // 2. Find the chart body. Standard is `chart.json` (or the name in
    //    `info.chart`); samples use a song-named JSON. Never infer the inner
    //    format from the extension.
    let chart_entry = if !info.chart.is_empty() && entries.contains_key(&info.chart) {
        Some(info.chart.clone())
    } else {
        entries
            .keys()
            .find(|k| {
                (k.ends_with(".json") && !k.ends_with(".json.map") && k.as_str() != "extra.json")
                    || k.ends_with(".pec")
            })
            .cloned()
    };
    let Some(chart_entry) = chart_entry else {
        bail!("no chart body (JSON or PEC) found in package");
    };
    let chart_source = String::from_utf8(entries[&chart_entry].clone())
        .with_context(|| format!("chart body {chart_entry} is not valid UTF-8"))?;

    // 3. Identify format from content, then parse.
    let format = detect_format(&chart_source, &info.format);
    let (rpe, official, pec) = match format {
        ChartFormat::Rpe => (Some(parse_rpe(&chart_source)?), None, None),
        ChartFormat::Phigros => (None, Some(parse_official(&chart_source)?), None),
        ChartFormat::Pec => {
            // Validate the PEC grammar at import time so errors surface early.
            crate::pec::parse_pec(&chart_source)
                .with_context(|| format!("chart body {chart_entry} is not a valid PEC chart"))?;
            (None, None, Some(PecChart { lines: chart_source.lines().map(str::to_string).collect() }))
        }
    };

    // 4. prpr extra.json.
    let extra = entries.get("extra.json").map(|b| parse_extra(b)).transpose()?;

    let document = ChartDocument {
        info,
        format,
        rpe,
        official,
        pec,
        extra,
    };

    Ok(ChartPackage {
        entries,
        document,
        chart_source,
        chart_entry,
        diagnostics,
    })
}

/// Detect the chart format from content, honouring an explicit `info.format`.
pub fn detect_format(source: &str, hint: &Option<ChartFormat>) -> ChartFormat {
    if let Some(f) = hint {
        return *f;
    }
    if let Ok(v) = serde_json::from_str::<Value>(source) {
        let obj = v.as_object();
        if obj.map_or(false, |o| o.contains_key("META") && o.contains_key("BPMList")) {
            return ChartFormat::Rpe;
        }
        if obj.map_or(false, |o| o.contains_key("judgeLineList") && (o.contains_key("formatVersion") || o.contains_key("blockAreaList"))) {
            return ChartFormat::Phigros;
        }
    }
    // Fall back to a heuristic on the first non-comment line.
    let first = source.lines().find(|l| !l.trim().is_empty());
    if first.map_or(false, |l| l.contains('{')) {
        // JSON but unrecognised: assume Official, the most common Phigros body.
        ChartFormat::Phigros
    } else {
        ChartFormat::Pec
    }
}

/// Parse `info.yml` metadata.
pub fn parse_info_yml(bytes: &[u8]) -> Result<ChartInfo> {
    let text = std::str::from_utf8(bytes).context("info.yml is not valid UTF-8")?;
    serde_yaml::from_str::<ChartInfo>(text).context("failed to parse info.yml")
}

/// Parse the legacy `info.txt` metadata used by many real charts.
///
/// Format is one `Key: Value` line per field. Unknown keys are preserved.
pub fn parse_info_txt(bytes: &[u8]) -> Result<ChartInfo> {
    let text = std::str::from_utf8(bytes).context("info.txt is not valid UTF-8")?;
    let mut info = ChartInfo::new_default();
    let mut extra = ExtraFields::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = match line.split_once(':') {
            Some((k, v)) => (k.trim().to_string(), v.trim().to_string()),
            None => continue,
        };
        match key.as_str() {
            "Name" | "name" => info.name = value,
            "Song" | "song" | "music" => info.music = value,
            "Picture" | "picture" | "illustration" => info.illustration = value,
            "Chart" | "chart" => info.chart = value,
            "Level" | "level" => info.level = value,
            "Composer" | "composer" => info.composer = value,
            "Illustrator" | "illustrator" => info.illustrator = value,
            "Charter" | "charter" => info.charter = value,
            "Difficulty" | "difficulty" => {
                if let Ok(d) = value.parse() {
                    info.difficulty = d;
                }
            }
            "Offset" | "offset" => {
                if let Ok(o) = value.parse() {
                    info.offset = o;
                }
            }
            "AspectRatio" | "aspectRatio" => {
                if let Ok(a) = value.parse() {
                    info.aspect_ratio = a;
                }
            }
            "BackgroundDim" | "backgroundDim" => {
                if let Ok(b) = value.parse() {
                    info.background_dim = b;
                }
            }
            "LineLength" | "lineLength" => {
                if let Ok(l) = value.parse() {
                    info.line_length = l;
                }
            }
            "Tags" | "tags" => info.tags = value.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
            _ => {
                if let Ok(v) = serde_json::from_str::<Value>(&format!("\"{}\"", value.replace('"', "\\\""))) {
                    extra.insert(key, v);
                }
            }
        }
    }
    info.extra = extra;
    Ok(info)
}

/// Parse an RPE chart body.
pub fn parse_rpe(source: &str) -> Result<RpeChart> {
    serde_json::from_str::<RpeChart>(source).context("failed to parse RPE chart JSON")
}

/// Parse an Official / Phigros chart body.
pub fn parse_official(source: &str) -> Result<OfficialChart> {
    serde_json::from_str::<OfficialChart>(source).context("failed to parse Official chart JSON")
}

/// Parse a prpr `extra.json`.
pub fn parse_extra(bytes: &[u8]) -> Result<ExtraChart> {
    let text = std::str::from_utf8(bytes).context("extra.json is not valid UTF-8")?;
    serde_json::from_str::<ExtraChart>(text).context("failed to parse extra.json")
}

/// Build a BPM list from RPE `BPMList` items.
pub fn rpe_bpm_list(chart: &RpeChart) -> BpmList {
    BpmList::new(chart.bpm_list.iter().map(|b| (b.start_time.beats(), b.bpm)).collect())
}

/// Effective per-line BPM map for an RPE judge line (nowBpm / bpmfactor).
pub fn rpe_line_bpm_list(chart: &RpeChart, line: &RpeJudgeLine) -> BpmList {
    // `bpmfactor` divides the tempo: effective BPM = nowBpm / bpmfactor.
    // A missing, non-finite or non-positive factor means "no scaling"; the
    // struct default is 0.0, which must not be applied literally.
    let factor = line.bpmfactor;
    if factor.is_finite() && factor > 0.0 && (factor - 1.0).abs() > 1e-12 {
        rpe_bpm_list(chart).scaled(factor)
    } else {
        rpe_bpm_list(chart)
    }
}

/// Official time unit: seconds per tick = 60 / 32 / bpm.
pub fn official_seconds_per_tick(bpm: f64) -> f64 {
    if bpm > 0.0 {
        60.0 / bpm / 32.0
    } else {
        0.0
    }
}

/// Convert an Official `time` (ticks) to seconds for a given line BPM.
pub fn official_tick_to_seconds(ticks: f64, bpm: f64) -> f64 {
    ticks * official_seconds_per_tick(bpm)
}

/// RPE note type names. Note: Official uses a different mapping.
pub fn rpe_note_type_name(kind: u8) -> &'static str {
    match kind {
        1 => "Tap",
        2 => "Hold",
        3 => "Flick",
        4 => "Drag",
        _ => "Unknown",
    }
}

/// Official note type names. Note: different from RPE.
pub fn official_note_type_name(kind: u8) -> &'static str {
    match kind {
        1 => "Tap",
        2 => "Drag",
        3 => "Hold",
        4 => "Flick",
        _ => "Unknown",
    }
}

/// Parse a `[b, m, s]` triple into an exact [`Triple`].
pub fn triple_from_value(v: &Value) -> Triple {
    match v {
        Value::Array(a) if a.len() >= 3 => Triple {
            integer: a[0].as_i64().unwrap_or(0),
            numerator: a[1].as_i64().unwrap_or(0).max(0) as u32,
            denominator: a[2].as_i64().unwrap_or(1).max(1) as u32,
        },
        Value::Number(n) => Triple::from_beats(n.as_f64().unwrap_or(0.0)),
        _ => Triple::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detect_rpe_and_official() {
        let rpe = json!({"META":{},"BPMList":[],"judgeLineList":[]}).to_string();
        assert_eq!(detect_format(&rpe, &None), ChartFormat::Rpe);
        let pgr = json!({"formatVersion":3,"offset":0,"judgeLineList":[]}).to_string();
        assert_eq!(detect_format(&pgr, &None), ChartFormat::Phigros);
        assert_eq!(detect_format(&pgr, &Some(ChartFormat::Rpe)), ChartFormat::Rpe);
    }

    #[test]
    fn info_txt_parsing() {
        let text = "Name: Desultory Signals\nSong: song.ogg\nPicture: bg.png\nChart: chart.json\nLevel: AT Lv.21\nComposer: technoplanet\nIllustrator: UK\nCharter: UK\n";
        let info = parse_info_txt(text.as_bytes()).unwrap();
        assert_eq!(info.name, "Desultory Signals");
        assert_eq!(info.music, "song.ogg");
        assert_eq!(info.chart, "chart.json");
        assert_eq!(info.level, "AT Lv.21");
    }

    #[test]
    fn official_time_unit() {
        // 202 BPM -> 60/202/32 s per tick.
        assert!((official_seconds_per_tick(202.0) - 60.0 / 202.0 / 32.0).abs() < 1e-12);
    }
}
