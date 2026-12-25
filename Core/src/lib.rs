//! Phi-Editor chart core.
//!
//! A platform-neutral, dependency-light implementation of the Phigros chart
//! format family used by the editor and its runtime:
//!
//! * [`math`] — 2D vectors, RGBA colours and affine matrices.
//! * [`time`] — exact RPE beat triples, multi-BPM tempo maps and offsets.
//! * [`tween`] — RPE easings, official block-area easings, Bezier and clamping.
//! * [`model`] — the editable, serialisable chart document model.
//! * [`parse`] — Official / RPE / PEC / prpr `extra.json` / `info.yml` readers.
//! * [`runtime`] — time-based event and note evaluation.
//! * [`export`] — writer for each format, with lossless round-trip guarantees.
//! * [`check`] — format and compatibility diagnostics.

pub mod math;
pub mod model;
pub mod pec;
pub mod effect;
pub mod snapshot;
pub mod edit;
pub mod ffi;
pub mod respack;
pub mod parse;
pub mod runtime;
pub mod time;
pub mod tween;
pub mod export;
pub mod check;

pub use model::*;
pub use parse::*;
pub use runtime::*;
pub use export::*;
pub use check::*;
pub use pec::*;
pub use effect::*;
pub use snapshot::*;
pub use edit::*;
pub use ffi::*;
pub use respack::*;

/// Library version, surfaced to the app and to the compatibility report.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
