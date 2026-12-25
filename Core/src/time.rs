//! Time model: the RPE beat triple, multi-BPM tempo maps, and the conversion
//! helpers shared by editing, preview, gameplay and export.
//!
//! One authoring representation is kept exact: the RPE `Triple` `[b, m, s]`
//! means `b + m / s` beats. Internal evaluation uses `f64` seconds, but all
//! editor-visible beat arithmetic goes through the exact triple so repeated
//! edits do not accumulate floating-point drift.

use serde::ser::SerializeTupleStruct;

/// An exact RPE beat position: `integer + numerator / denominator`.
///
/// Serialised as the `[b, m, s]` triple used by RPE and prpr `extra.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Triple {
    pub integer: i64,
    pub numerator: u32,
    pub denominator: u32,
}

impl serde::Serialize for Triple {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let t = self.normalise();
        let mut tup = s.serialize_tuple_struct("Triple", 3)?;
        tup.serialize_field(&t.integer)?;
        tup.serialize_field(&t.numerator)?;
        tup.serialize_field(&t.denominator)?;
        tup.end()
    }
}

impl<'de> serde::Deserialize<'de> for Triple {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Vec::<i64>::deserialize(d)?;
        if v.len() < 3 {
            return Err(serde::de::Error::invalid_length(v.len(), &"a 3-element [b, m, s] triple"));
        }
        Ok(Triple {
            integer: v[0],
            numerator: v[1].max(0) as u32,
            denominator: if v[2] > 0 { v[2] as u32 } else { 1 },
        })
    }
}

impl Default for Triple {
    fn default() -> Self {
        Triple {
            integer: 0,
            numerator: 0,
            denominator: 1,
        }
    }
}

impl Triple {
    pub const ZERO: Triple = Triple {
        integer: 0,
        numerator: 0,
        denominator: 1,
    };

    /// Beat value as a floating point number.
    pub fn beats(&self) -> f64 {
        self.integer as f64 + self.numerator as f64 / self.denominator.max(1) as f64
    }

    /// Normalise the fractional part into `[0, 1)` with a positive denominator.
    pub fn normalise(mut self) -> Triple {
        if self.denominator == 0 {
            self.denominator = 1;
        }
        while self.numerator >= self.denominator {
            self.integer += 1;
            self.numerator -= self.denominator;
        }
        let g = gcd(self.numerator, self.denominator.max(1));
        if g > 1 {
            self.numerator /= g;
            self.denominator /= g;
        }
        self
    }

    /// Exact addition of two beat triples.
    pub fn add(self, o: Triple) -> Triple {
        let a = self.normalise();
        let b = o.normalise();
        let d = lcm(a.denominator, b.denominator);
        let num = a.numerator as i64 * (d / a.denominator) as i64
            + b.numerator as i64 * (d / b.denominator) as i64;
        let int = a.integer + b.integer + (num / d as i64);
        let num = ((num % d as i64) + d as i64) % d as i64;
        Triple {
            integer: int,
            numerator: num as u32,
            denominator: d,
        }
        .normalise()
    }

    /// Exact subtraction.
    pub fn sub(self, o: Triple) -> Triple {
        let a = self.normalise();
        let b = o.normalise();
        let d = lcm(a.denominator, b.denominator);
        let num = a.numerator as i64 * (d / a.denominator) as i64
            - b.numerator as i64 * (d / b.denominator) as i64;
        let int = a.integer - b.integer + (num / d as i64);
        let num = ((num % d as i64) + d as i64) % d as i64;
        Triple {
            integer: int,
            numerator: num as u32,
            denominator: d,
        }
        .normalise()
    }

    pub fn scale(self, k: i64) -> Triple {
        Triple {
            integer: self.integer * k,
            numerator: (self.numerator as i64 * k).max(0) as u32,
            denominator: self.denominator,
        }
        .normalise()
    }

    /// Quantise an arbitrary beat value to the nearest multiple of `step` beats.
    pub fn snap_to(value: f64, step: f64) -> Triple {
        if step.abs() < 1e-12 {
            return Triple::from_beats(value);
        }
        let q = (value / step).round() * step;
        Triple::from_beats(q)
    }

    /// Build a triple from a floating-point beat value, keeping an exact
    /// representation for common denominators.
    pub fn from_beats(value: f64) -> Triple {
        if value.is_finite() {
            let int = value.floor() as i64;
            let frac = value - int as f64;
            // Try a small set of denominators for a compact exact triple.
            for den in [1u64, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 100, 128, 256] {
                let num = (frac * den as f64).round();
                if (frac * den as f64 - num).abs() < 1e-9 {
                    return Triple {
                        integer: int,
                        numerator: num as u32,
                        denominator: den as u32,
                    }
                    .normalise();
                }
            }
        }
        Triple {
            integer: value as i64,
            numerator: 0,
            denominator: 1,
        }
    }

    /// Render in the human-friendly `12:1/4` form.
    pub fn display(&self) -> String {
        let t = self.normalise();
        if t.numerator == 0 {
            format!("{}", t.integer)
        } else {
            format!("{}:{}/{}", t.integer, t.numerator, t.denominator)
        }
    }
}

impl From<f64> for Triple {
    fn from(v: f64) -> Self {
        Triple::from_beats(v)
    }
}

impl From<Triple> for f64 {
    fn from(t: Triple) -> f64 {
        t.beats()
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    let mut a = a;
    let mut b = b;
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn lcm(a: u32, b: u32) -> u32 {
    if a == 0 || b == 0 {
        return 1;
    }
    (a / gcd(a, b)) * b
}

/// A segmented tempo map.
///
/// Segments are stored as `(beat, bpm)`. Time is integrated piecewise:
/// `seconds += (next_beat - beat) * 60 / bpm`. This matches the reference
/// runtime and makes multi-BPM charts exact.
#[derive(Clone, Debug, Default)]
pub struct BpmList {
    elements: Vec<(f64, f64, f64)>, // (beat, seconds, bpm)
}

impl BpmList {
    pub fn new(ranges: Vec<(f64, f64)>) -> Self {
        let mut elements = Vec::new();
        let mut time = 0.0;
        let mut last_beats = 0.0;
        let mut last_bpm: Option<f64> = None;
        for (now_beats, bpm) in ranges {
            if let Some(bpm) = last_bpm {
                time += (now_beats - last_beats) * (60.0 / bpm);
            }
            last_beats = now_beats;
            last_bpm = Some(bpm);
            elements.push((now_beats, time, bpm));
        }
        BpmList { elements }
    }

    /// Rebuild the map with every segment's BPM divided by `factor`, matching
    /// RPE's per-line `bpmfactor` (effective BPM = nowBpm / bpmfactor).
    pub fn scaled(&self, factor: f64) -> Self {
        let ranges = self
            .elements
            .iter()
            .map(|&(beat, _, bpm)| (beat, bpm / factor))
            .collect();
        BpmList::new(ranges)
    }

    pub fn points(&self) -> &[(f64, f64, f64)] {
        &self.elements
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn time_beats(&self, beats: f64) -> f64 {
        if self.elements.is_empty() {
            return beats * (60.0 / 120.0);
        }
        let idx = self.elements.partition_point(|e| e.0 <= beats).saturating_sub(1);
        let (start_beats, time, bpm) = self.elements[idx];
        time + (beats - start_beats) * (60.0 / bpm)
    }

    pub fn beat(&self, time: f64) -> f64 {
        if self.elements.is_empty() {
            return time / (60.0 / 120.0);
        }
        let idx = self.elements.partition_point(|e| e.1 <= time).saturating_sub(1);
        let (beats, start_time, bpm) = self.elements[idx];
        beats + (time - start_time) / (60.0 / bpm)
    }

    pub fn now_bpm(&self, time: f64) -> f64 {
        if self.elements.is_empty() {
            return 120.0;
        }
        let idx = self.elements.partition_point(|e| e.1 <= time).saturating_sub(1);
        self.elements[idx].2
    }

    /// Beat -> seconds for a single (possibly multi-BPM) map.
    pub fn beat_to_seconds(&self, beats: f64) -> f64 {
        self.time_beats(beats)
    }

    /// Seconds -> beat for a single map.
    pub fn seconds_to_beat(&self, seconds: f64) -> f64 {
        self.beat(seconds)
    }
}

/// Offset semantics differ per format; the editor exposes these explicitly and
/// never sums them blindly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffsetSource {
    /// `info.yml` `offset`, in seconds. Positive = the chart starts later.
    PhiraInfoSeconds,
    /// RPE `META.offset`, in milliseconds. Positive = the music starts later.
    RpeMetaMilliseconds,
    /// Official `offset`, in seconds. Positive = the chart is ahead of music.
    OfficialSeconds,
    /// PEC first line, in milliseconds (before the documented 175 ms fix).
    PecMilliseconds,
}

impl OffsetSource {
    /// Convert a raw stored value into chart-relative seconds.
    pub fn to_chart_seconds(self, raw: f64) -> f64 {
        match self {
            OffsetSource::PhiraInfoSeconds => raw,
            OffsetSource::RpeMetaMilliseconds => raw / 1000.0,
            OffsetSource::OfficialSeconds => raw,
            OffsetSource::PecMilliseconds => raw / 1000.0 - 0.15,
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            OffsetSource::PhiraInfoSeconds | OffsetSource::OfficialSeconds => "s",
            OffsetSource::RpeMetaMilliseconds | OffsetSource::PecMilliseconds => "ms",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triple_beats_are_exact() {
        let t = Triple {
            integer: 12,
            numerator: 1,
            denominator: 4,
        };
        assert_eq!(t.beats(), 12.25);
        assert_eq!(t.display(), "12:1/4");
    }

    #[test]
    fn triple_add_does_not_drift() {
        let mut acc = Triple::ZERO;
        for _ in 0..1000 {
            acc = acc.add(Triple {
                integer: 0,
                numerator: 1,
                denominator: 3,
            });
        }
        assert_eq!(acc.beats(), 1000.0 / 3.0);
        assert_eq!(acc.display(), "333:1/3");
    }

    #[test]
    fn triple_normalise_handles_improper_fractions() {
        let t = Triple {
            integer: 1,
            numerator: 5,
            denominator: 4,
        }
        .normalise();
        assert_eq!(t.integer, 2);
        assert_eq!(t.numerator, 1);
        assert_eq!(t.denominator, 4);
    }

    #[test]
    fn snap_to_quarter_beats() {
        let snapped = Triple::snap_to(2.27, 0.25);
        assert_eq!(snapped.beats(), 2.25);
    }

    #[test]
    fn multi_bpm_integrates_piecewise() {
        let bpm = BpmList::new(vec![(0.0, 120.0), (4.0, 180.0), (10.0, 90.0)]);
        // 4 beats at 120 bpm = 2s; 6 beats at 180 = 2s; total 4s at beat 10.
        assert_eq!(bpm.time_beats(4.0), 2.0);
        assert_eq!(bpm.time_beats(10.0), 4.0);
        assert_eq!(bpm.beat(4.0), 10.0);
        assert_eq!(bpm.now_bpm(2.001), 180.0);
        assert_eq!(bpm.now_bpm(4.001), 90.0);
    }

    #[test]
    fn bpmfactor_scales_time_by_division() {
        let base = BpmList::new(vec![(0.0, 120.0)]);
        let scaled = base.scaled(2.0);
        // Effective bpm = 120 / 2 = 60 -> 2 beats = 2 seconds.
        assert_eq!(scaled.time_beats(2.0), 2.0);
    }

    #[test]
    fn offset_conversions() {
        assert_eq!(OffsetSource::PhiraInfoSeconds.to_chart_seconds(1.5), 1.5);
        assert_eq!(OffsetSource::RpeMetaMilliseconds.to_chart_seconds(250.0), 0.25);
        // PEC applies the documented 175 ms correction: 175 ms -> 0.025 s.
        assert!((OffsetSource::PecMilliseconds.to_chart_seconds(175.0) - 0.025).abs() < 1e-12);
        assert_eq!(OffsetSource::PecMilliseconds.to_chart_seconds(0.0), -0.15);
    }
}
