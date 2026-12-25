//! Resource pack (皮肤包) support.
//!
//! A resource pack is a ZIP with its own `info.yml` (a different data model
//! from a chart package's `info.yml`) plus the note images and hit sounds.
//! The required and optional files and the default configuration come from the
//! tutorial's chapter 2; the atlas dimensions are read from the pack, never
//! hard-coded.

use crate::model::ResPackInfo;
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;

/// Images every resource pack must provide.
pub const REQUIRED_IMAGES: [&str; 9] = [
    "click.png",
    "click_mh.png",
    "drag.png",
    "drag_mh.png",
    "flick.png",
    "flick_mh.png",
    "hold.png",
    "hold_mh.png",
    "hit_fx.png",
];

/// Optional hit sounds.
pub const OPTIONAL_SOUNDS: [&str; 4] = ["click.ogg", "drag.ogg", "flick.ogg", "ending.ogg"];

/// A loaded resource pack.
#[derive(Clone, Debug)]
pub struct ResPack {
    pub info: ResPackInfo,
    /// Archive entry name -> bytes, so the renderer can load the textures.
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Problems found while validating a pack.
#[derive(Clone, Debug)]
pub struct PackIssue {
    pub code: &'static str,
    pub message: String,
    pub severity: IssueSeverity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueSeverity {
    Error,
    Warning,
}

impl ResPackInfo {
    /// Defaults from the tutorial (chapter 2). Fields absent from a pack's
    /// `info.yml` get these values.
    pub fn new_default() -> Self {
        ResPackInfo {
            name: "Default".into(),
            author: "".into(),
            description: "".into(),
            hit_fx: vec![5, 6],
            hold_atlas: vec![50, 50],
            hold_atlas_mh: vec![50, 110],
            hit_fx_duration: 0.5,
            hit_fx_scale: 1.0,
            hit_fx_rotate: false,
            hit_fx_tinted: true,
            hide_particles: false,
            hold_keep_head: false,
            hold_repeat: false,
            hold_compact: false,
            color_perfect: 0xe1ffec9f,
            color_good: 0xebb4e1ff,
            ..Default::default()
        }
    }
}

/// Open a resource pack from ZIP bytes.
pub fn open_respack(bytes: &[u8]) -> Result<ResPack> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("resource pack is not a ZIP archive")?;
    let mut files = BTreeMap::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        if f.name().ends_with('/') {
            continue;
        }
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut buf)?;
        files.insert(f.name().to_string(), buf);
    }
    let info_bytes = files
        .get("info.yml")
        .context("resource pack is missing info.yml")?;
    let text = std::str::from_utf8(info_bytes).context("info.yml is not valid UTF-8")?;
    let info: ResPackInfo = serde_yaml::from_str(text).context("failed to parse the resource pack info.yml")?;
    Ok(ResPack { info, files })
}

/// Check that a pack contains everything it promises.
///
/// A missing required image is an error; a missing optional sound is a
/// warning. Atlas dimensions are validated against the pack's own settings
/// rather than any fixed size.
pub fn validate_respack(pack: &ResPack) -> Vec<PackIssue> {
    let mut out = Vec::new();
    for name in REQUIRED_IMAGES {
        if !pack.files.contains_key(name) {
            out.push(PackIssue {
                code: "missing-image",
                message: format!("required image '{name}' is missing"),
                severity: IssueSeverity::Error,
            });
        }
    }
    for name in OPTIONAL_SOUNDS {
        if !pack.files.contains_key(name) {
            out.push(PackIssue {
                code: "missing-sound",
                message: format!("optional sound '{name}' is missing; the default hit sound will be used"),
                severity: IssueSeverity::Warning,
            });
        }
    }
    for (field, atlas) in [("holdAtlas", &pack.info.hold_atlas), ("holdAtlasMH", &pack.info.hold_atlas_mh)] {
        if atlas.len() != 2 || atlas.iter().any(|v| *v == 0) {
            out.push(PackIssue {
                code: "bad-atlas",
                message: format!("{field} must be two positive dimensions, got {atlas:?}"),
                severity: IssueSeverity::Warning,
            });
        }
    }
    if pack.info.hit_fx.len() != 2 || pack.info.hit_fx.iter().any(|v| *v == 0) {
        out.push(PackIssue {
            code: "bad-hitfx",
            message: format!("hitFx must be a [columns, rows] pair, got {:?}", pack.info.hit_fx),
            severity: IssueSeverity::Warning,
        });
    }
    if !(0.0..=1.0).contains(&pack.info.hit_fx_scale) || pack.info.hit_fx_scale < 0.0 {
        out.push(PackIssue {
            code: "bad-hitfx-scale",
            message: "hitFxScale must be non-negative".into(),
            severity: IssueSeverity::Warning,
        });
    }
    out
}

/// Parse a 32-bit hex colour such as `0xe1ffec9f` into RGBA components.
pub fn parse_hex_color(v: u32) -> [u8; 4] {
    [(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// Split a hold texture into tail, body and head rectangles given the atlas
/// dimensions (in atlas cells, not pixels — the renderer multiplies by the
/// texture size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldAtlas {
    pub columns: f64,
    pub rows: f64,
}

impl HoldAtlas {
    pub fn new(columns: f64, rows: f64) -> Self {
        HoldAtlas { columns, rows }
    }

    /// Whether the pack repeats the body texture along the hold.
    pub fn body_repeat(&self) -> bool {
        self.rows > 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn pack_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let opts = zip::write::FileOptions::default();
            for (name, data) in entries {
                z.start_file(*name, opts).unwrap();
                z.write_all(data).unwrap();
            }
            z.finish().unwrap();
        }
        buf
    }

    #[test]
    fn default_configuration_matches_the_tutorial() {
        let i = ResPackInfo::new_default();
        assert_eq!(i.hit_fx_duration, 0.5);
        assert_eq!(i.hit_fx_scale, 1.0);
        assert_eq!(i.hit_fx_rotate, false);
        assert_eq!(i.hit_fx_tinted, true);
        assert_eq!(i.hide_particles, false);
        assert_eq!(i.hold_keep_head, false);
        assert_eq!(i.hold_repeat, false);
        assert_eq!(i.hold_compact, false);
        assert_eq!(i.color_perfect, 0xe1ffec9f);
        assert_eq!(i.color_good, 0xebb4e1ff);
        assert_eq!(i.hit_fx, vec![5, 6]);
        assert_eq!(i.hold_atlas, vec![50, 50]);
        assert_eq!(i.hold_atlas_mh, vec![50, 110]);
    }

    #[test]
    fn missing_required_images_are_errors() {
        let bytes = pack_zip(&[("info.yml", b"name: Test\nauthor: A\n")]);
        let pack = open_respack(&bytes).unwrap();
        let issues = validate_respack(&pack);
        let errors: Vec<_> = issues.iter().filter(|i| i.severity == IssueSeverity::Error).collect();
        assert_eq!(errors.len(), REQUIRED_IMAGES.len());
    }

    #[test]
    fn complete_pack_has_no_errors() {
        let mut entries: Vec<(String, Vec<u8>)> = vec![("info.yml".into(), b"name: Test\nauthor: A\n".to_vec())];
        for name in REQUIRED_IMAGES.iter().chain(OPTIONAL_SOUNDS.iter()) {
            entries.push((name.to_string(), vec![0u8]));
        }
        let refs: Vec<(&str, &[u8])> = entries.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        let bytes = pack_zip(&refs);
        let pack = open_respack(&bytes).unwrap();
        let issues = validate_respack(&pack);
        assert!(issues.iter().all(|i| i.severity != IssueSeverity::Error), "{issues:?}");
    }

    #[test]
    fn missing_info_yml_is_an_error() {
        let bytes = pack_zip(&[("click.png", &[0u8])]);
        assert!(open_respack(&bytes).is_err());
    }

    #[test]
    fn atlas_is_not_hard_coded() {
        // A pack may declare any atlas size; the default example is not fixed.
        let bytes = pack_zip(&[("info.yml", b"name: T\nholdAtlas: [98, 98]\nholdAtlasMH: [98, 98]\nhitFx: [4, 4]\n")]);
        let pack = open_respack(&bytes).unwrap();
        assert_eq!(pack.info.hold_atlas, vec![98, 98]);
        assert_eq!(pack.info.hit_fx, vec![4, 4]);
    }

    #[test]
    fn hex_colours_unpack() {
        assert_eq!(parse_hex_color(0xe1ffec9f), [0xe1, 0xff, 0xec, 0x9f]);
    }
}