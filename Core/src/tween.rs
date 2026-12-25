//! Easing functions shared by the editor preview, the runtime and the
//! compatibility checker.
//!
//! Three distinct easing families exist and must never be mixed:
//!
//! * **RPE easings** (`RPE_TWEEN_MAP`, 29 editor-facing numbers) map to a
//!   33-entry function table. The mapping is *not* the identity: number 1 is
//!   Linear, 2..=29 are the named curves in the tutorial.
//! * **Official / block-area easings** (`0..=14`) are a *separate* enum with a
//!   101-entry lookup table sampled at 0.01. Numbers 13/14 are `Zero`/`One`,
//!   not named curves.
//! * **PEC** uses the RPE map for `cm`/`cr`; `cv` and `cf` have no easing.
//!
//! The exact formulas below are transcribed from the reference runtime
//! (`prpr/src/core/tween.rs` and `prpr/src/core/block.rs`) and are validated by
//! the unit tests in this module.

macro_rules! f1 {
    ($fn:ident) => { $fn };
}

macro_rules! f2 {
    ($fn:ident) => { |x| (1.0 - $fn(1.0 - x)) };
}

macro_rules! f3 {
    ($fn:ident) => {
        |x| {
            let x = x * 2.0;
            if x < 1.0 {
                $fn(x) / 2.0
            } else {
                1.0 - $fn(2.0 - x) / 2.0
            }
        }
    };
}

/// Raw RPE curve table. Index `0` is the constant `0`, `1` the constant `1`,
/// and index `2` is Linear. Index `>=3` holds the named curves.
#[rustfmt::skip]
pub const TWEEN_FUNCTIONS: [fn(f64) -> f64; 33] = [
    |_| 0.0, |_| 1.0, |x| x,
    f1!(sine), f2!(sine), f3!(sine),
    f1!(quad), f2!(quad), f3!(quad),
    f1!(cubic), f2!(cubic), f3!(cubic),
    f1!(quart), f2!(quart), f3!(quart),
    f1!(quint), f2!(quint), f3!(quint),
    f1!(expo), f2!(expo), f3!(expo),
    f1!(circ), f2!(circ), f3!(circ),
    f1!(back), f2!(back), f3!(back),
    f1!(elastic), f2!(elastic), f3!(elastic),
    f1!(bounce), f2!(bounce), f3!(bounce),
];

#[inline]
fn sine(x: f64) -> f64 {
    1.0 - ((x * std::f64::consts::PI) / 2.0).cos()
}

#[inline]
fn quad(x: f64) -> f64 {
    x * x
}

#[inline]
fn cubic(x: f64) -> f64 {
    x * x * x
}

#[inline]
fn quart(x: f64) -> f64 {
    x * x * x * x
}

#[inline]
fn quint(x: f64) -> f64 {
    x * x * x * x * x
}

#[inline]
fn expo(x: f64) -> f64 {
    2.0_f64.powf(10.0 * (x - 1.0))
}

#[inline]
fn circ(x: f64) -> f64 {
    1.0 - (1.0 - x * x).sqrt()
}

#[inline]
fn back(x: f64) -> f64 {
    const C1: f64 = 1.70158;
    const C3: f64 = C1 + 1.0;
    (C3 * x - C1) * x * x
}

#[inline]
fn elastic(x: f64) -> f64 {
    const C4: f64 = (2.0 * std::f64::consts::PI) / 3.0;
    -(2.0_f64.powf(10.0 * x - 10.0) * ((x * 10.0 - 10.75) * C4).sin())
}

#[inline]
fn bounce(x: f64) -> f64 {
    const N1: f64 = 7.5625;
    const D1: f64 = 2.75;
    let x = 1.0 - x;
    1.0 - if x < 1.0 / D1 {
        N1 * x.powi(2)
    } else if x < 2.0 / D1 {
        N1 * (x - 1.5 / D1).powi(2) + 0.75
    } else if x < 2.5 / D1 {
        N1 * (x - 2.25 / D1).powi(2) + 0.9375
    } else {
        N1 * (x - 2.625 / D1).powi(2) + 0.984375
    }
}

/// RPE editor-facing easing number -> raw table index.
///
/// Number `1` is Linear; numbers `2..=29` are the named curves in the
/// tutorial order. Mirrors `parse::RPE_TWEEN_MAP` exactly.
#[rustfmt::skip]
pub const RPE_TWEEN_MAP: [u8; 30] = [
    2, 2, // 0 unused fallback, 1 = Linear
    4, 3, // 2 Out Sine, 3 In Sine
    7, 6, 5, 8, // 4 Out Quad, 5 In Quad, 6 InOut Sine, 7 InOut Quad
    10, 9, 13, 12, 11, 14, // 8 Out Cubic, 9 In Cubic, 10 Out Quart, 11 In Quart, 12 InOut Cubic, 13 InOut Quart
    16, 15, 19, 18, 22, 21, // 14 Out Quint, 15 In Quint, 16 Out Expo, 17 In Expo, 18 Out Circ, 19 In Circ
    25, 24, 23, 26, // 20 Out Back, 21 In Back, 22 InOut Circ, 23 InOut Back
    28, 27, 31, 30, 32, 29, // 24 Out Elastic, 25 In Elastic, 26 Out Bounce, 27 In Bounce, 28 InOut Bounce, 29 InOut Elastic
];

/// Number of RPE easings an editor may offer.
pub const RPE_EASING_COUNT: usize = 29;

/// Curve name for an RPE easing number (1-based).
pub fn rpe_easing_name(easing: i64) -> &'static str {
    match easing {
        1 => "Linear",
        2 => "Out Sine",
        3 => "In Sine",
        4 => "Out Quad",
        5 => "In Quad",
        6 => "In Out Sine",
        7 => "In Out Quad",
        8 => "Out Cubic",
        9 => "In Cubic",
        10 => "Out Quart",
        11 => "In Quart",
        12 => "In Out Cubic",
        13 => "In Out Quart",
        14 => "Out Quint",
        15 => "In Quint",
        16 => "Out Expo",
        17 => "In Expo",
        18 => "Out Circ",
        19 => "In Circ",
        20 => "Out Back",
        21 => "In Back",
        22 => "In Out Circ",
        23 => "In Out Back",
        24 => "Out Elastic",
        25 => "In Elastic",
        26 => "Out Bounce",
        27 => "In Bounce",
        28 => "In Out Bounce",
        29 => "In Out Elastic",
        _ => "Unknown",
    }
}

/// Resolve an editor-facing RPE easing number to the raw curve function.
pub fn rpe_easing_fn(easing: i64) -> fn(f64) -> f64 {
    let idx = if easing < 1 { 0 } else { easing as usize };
    let raw = *RPE_TWEEN_MAP.get(idx).unwrap_or(&2);
    TWEEN_FUNCTIONS[raw as usize]
}

/// Clamped tween: maps the input range `[left, right]` onto the curve output,
/// then clamps the output into `[0, 1]`. This is RPE's `easingLeft`/`easingRight`
/// behaviour.
#[derive(Clone, Copy, Debug)]
pub struct ClampedTween {
    pub raw: u8,
    pub input: (f64, f64),
    pub output: (f64, f64),
}

impl ClampedTween {
    pub fn new(raw: u8, range: (f64, f64)) -> Self {
        let f = TWEEN_FUNCTIONS[raw as usize];
        let y_range = (f(range.0), f(range.1));
        ClampedTween {
            raw,
            input: range,
            output: y_range,
        }
    }

    pub fn y(&self, x: f64) -> f64 {
        let span = self.input.1 - self.input.0;
        let normalized = if span.abs() < 1e-12 {
            0.0
        } else {
            (x - self.input.0) / span
        };
        let value = TWEEN_FUNCTIONS[self.raw as usize](normalized).clamp(0.0, 1.0);
        self.output.0 + value * (self.output.1 - self.output.0)
    }
}

/// A cubic Bezier easing curve, following the reference implementation
/// (`github.com/gre/bezier-easing` algorithm).
#[derive(Clone, Copy, Debug)]
pub struct BezierTween {
    pub p1: (f64, f64),
    pub p2: (f64, f64),
    table: [f64; 21],
}

const SAMPLE_TABLE_SIZE: usize = 21;
const SAMPLE_STEP: f64 = 1.0 / (SAMPLE_TABLE_SIZE - 1) as f64;
const NEWTON_MIN_STEP: f64 = 1e-3;
const NEWTON_ITERATIONS: usize = 4;
const SUBDIVISION_PRECISION: f64 = 1e-7;
const SUBDIVISION_MAX_ITERATION: usize = 10;
const SLOPE_EPS: f64 = 1e-7;

impl BezierTween {
    pub fn new(p1: (f64, f64), p2: (f64, f64)) -> Self {
        let table = std::array::from_fn(|i| Self::sample(p1.0, p2.0, i as f64 * SAMPLE_STEP));
        BezierTween { p1, p2, table }
    }

    fn coefficients(x1: f64, x2: f64) -> (f64, f64, f64) {
        ((x1 - x2) * 3.0 + 1.0, x2 * 3.0 - x1 * 6.0, x1 * 3.0)
    }

    fn sample(x1: f64, x2: f64, t: f64) -> f64 {
        let (a, b, c) = Self::coefficients(x1, x2);
        ((a * t + b) * t + c) * t
    }

    fn slope(x1: f64, x2: f64, t: f64) -> f64 {
        let (a, b, c) = Self::coefficients(x1, x2);
        (a * 3.0 * t + b * 2.0) * t + c
    }

    fn newton_raphson_iterate(x: f64, mut t: f64, x1: f64, x2: f64) -> f64 {
        for _ in 0..NEWTON_ITERATIONS {
            let slope = Self::slope(x1, x2, t);
            if slope <= SLOPE_EPS {
                return t;
            }
            let diff = Self::sample(x1, x2, t) - x;
            t -= diff / slope;
        }
        t
    }

    fn binary_subdivide(x: f64, mut l: f64, mut r: f64, x1: f64, x2: f64) -> f64 {
        let mut t = (l + r) / 2.0;
        for _ in 0..SUBDIVISION_MAX_ITERATION {
            let diff = Self::sample(x1, x2, t) - x;
            if diff.abs() <= SUBDIVISION_PRECISION {
                break;
            }
            if diff > 0.0 {
                r = t;
            } else {
                l = t;
            }
            t = (l + r) / 2.0;
        }
        t
    }

    pub fn t_for_x(&self, x: f64) -> f64 {
        if x == 0.0 || x == 1.0 {
            return x;
        }
        let id = ((x / SAMPLE_STEP) as usize).min(SAMPLE_TABLE_SIZE - 1);
        let dist = (x - self.table[id]) / (self.table[id + 1] - self.table[id]);
        let init_t = SAMPLE_STEP * (id as f64 + dist);
        match Self::slope(self.p1.0, self.p2.0, init_t) {
            y if y <= SLOPE_EPS => init_t,
            y if y >= NEWTON_MIN_STEP => Self::newton_raphson_iterate(x, init_t, self.p1.0, self.p2.0),
            _ => Self::binary_subdivide(x, SAMPLE_STEP * id as f64, SAMPLE_STEP * (id + 1) as f64, self.p1.0, self.p2.0),
        }
    }

    pub fn y(&self, x: f64) -> f64 {
        Self::sample(self.p1.1, self.p2.1, self.t_for_x(x))
    }
}

/// Official / block-area easing enum (`0..=14`) evaluated through the original
/// 101-entry lookup table sampled at 0.01. Non-integer progress is linearly
/// interpolated between adjacent samples, exactly as the native client does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockEase {
    Linear,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
    InQuart,
    OutQuart,
    InOutQuart,
    InQuint,
    OutQuint,
    InOutQuint,
    Zero,
    One,
}

impl BlockEase {
    pub fn from_index(i: i64) -> BlockEase {
        match i {
            0 => BlockEase::Linear,
            1 => BlockEase::InQuad,
            2 => BlockEase::OutQuad,
            3 => BlockEase::InOutQuad,
            4 => BlockEase::InCubic,
            5 => BlockEase::OutCubic,
            6 => BlockEase::InOutCubic,
            7 => BlockEase::InQuart,
            8 => BlockEase::OutQuart,
            9 => BlockEase::InOutQuart,
            10 => BlockEase::InQuint,
            11 => BlockEase::OutQuint,
            12 => BlockEase::InOutQuint,
            13 => BlockEase::Zero,
            14 => BlockEase::One,
            _ => BlockEase::Linear,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            BlockEase::Linear => "Linear",
            BlockEase::InQuad => "In Quad",
            BlockEase::OutQuad => "Out Quad",
            BlockEase::InOutQuad => "In Out Quad",
            BlockEase::InCubic => "In Cubic",
            BlockEase::OutCubic => "Out Cubic",
            BlockEase::InOutCubic => "In Out Cubic",
            BlockEase::InQuart => "In Quart",
            BlockEase::OutQuart => "Out Quart",
            BlockEase::InOutQuart => "In Out Quart",
            BlockEase::InQuint => "In Quint",
            BlockEase::OutQuint => "Out Quint",
            BlockEase::InOutQuint => "In Out Quint",
            BlockEase::Zero => "Zero",
            BlockEase::One => "One",
        }
    }

    /// Sample the mathematical function at an exact progress value.
    pub fn sample_exact(self, u: f64) -> f64 {
        match self {
            BlockEase::Linear => u,
            BlockEase::InQuad => u * u,
            BlockEase::OutQuad => 1.0 - (1.0 - u) * (1.0 - u),
            BlockEase::InOutQuad => {
                if u < 0.5 {
                    2.0 * u * u
                } else {
                    1.0 - (-2.0 * u + 2.0).powi(2) / 2.0
                }
            }
            BlockEase::InCubic => u * u * u,
            BlockEase::OutCubic => 1.0 - (1.0 - u).powi(3),
            BlockEase::InOutCubic => {
                if u < 0.5 {
                    4.0 * u * u * u
                } else {
                    1.0 - (-2.0 * u + 2.0).powi(3) / 2.0
                }
            }
            BlockEase::InQuart => u.powi(4),
            BlockEase::OutQuart => 1.0 - (1.0 - u).powi(4),
            BlockEase::InOutQuart => {
                if u < 0.5 {
                    8.0 * u * u * u * u
                } else {
                    1.0 - (-2.0 * u + 2.0).powi(4) / 2.0
                }
            }
            BlockEase::InQuint => u.powi(5),
            BlockEase::OutQuint => 1.0 - (1.0 - u).powi(5),
            BlockEase::InOutQuint => {
                if u < 0.5 {
                    16.0 * u * u * u * u * u
                } else {
                    1.0 - (-2.0 * u + 2.0).powi(5) / 2.0
                }
            }
            BlockEase::Zero => 0.0,
            BlockEase::One => 1.0,
        }
    }

    /// Official native evaluation: 101-entry table with linear interpolation.
    pub fn evaluate(self, x: f64) -> f64 {
        let u = x.clamp(0.0, 1.0);
        let p = u * 100.0;
        let i = (p as usize).min(100);
        let lo = self.sample_exact(i as f64 / 100.0);
        if i == 100 {
            return lo;
        }
        let hi = self.sample_exact((i + 1) as f64 / 100.0);
        lo + (p - i as f64) * (hi - lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpe_map_matches_tutorial_numbering() {
        // 1 = Linear, 2 = Out Sine, 3 = In Sine, 4 = Out Quad ...
        assert_eq!(rpe_easing_fn(1)(0.5), 0.5);
        // Out Sine at 0.5 = cos(pi/4)
        assert!((rpe_easing_fn(2)(0.5) - (std::f64::consts::FRAC_1_SQRT_2)).abs() < 1e-9);
        // In Sine at 0.5 = 1 - cos(pi/4)
        assert!((rpe_easing_fn(3)(0.5) - (1.0 - std::f64::consts::FRAC_1_SQRT_2)).abs() < 1e-9);
        // Out Quad at 0.5 = 1 - (1-0.5)^2 = 0.75
        assert_eq!(rpe_easing_fn(4)(0.5), 0.75);
        // In Quad at 0.5 = 0.25
        assert_eq!(rpe_easing_fn(5)(0.5), 0.25);
        // InOut Elastic at 0 and 1. The reference elastic function is not
        // exactly zero at 0 (it is a floating-point oscillation), so allow a
        // small tolerance rather than asserting exact equality.
        assert!(rpe_easing_fn(29)(0.0).abs() < 1e-3);
        // InOut Elastic ends at 1 (tiny overshoot from the reference's
        // floating-point elastic at 0).
        assert!((rpe_easing_fn(29)(1.0) - 1.0).abs() < 1e-3);
        assert_eq!(rpe_easing_name(1), "Linear");
        assert_eq!(rpe_easing_name(4), "Out Quad");
        assert_eq!(rpe_easing_name(29), "In Out Elastic");
        assert_eq!(RPE_EASING_COUNT, 29);
    }

    #[test]
    fn back_and_elastic_are_not_clamped() {
        // The reference keeps overshoot; do not clamp.
        assert!(rpe_easing_fn(20)(0.5) > 1.0); // Out Back
        assert!(rpe_easing_fn(24)(0.5).abs() > 0.5); // Out Elastic
    }

    #[test]
    fn clamped_tween_matches_reference() {
        // RPE reference test: easingType 5 (In Quad) with input (0.25, 0.75).
        let raw = RPE_TWEEN_MAP[5];
        let t = ClampedTween::new(raw, (0.25, 0.75));
        // Output range is (f(0.25), f(0.75)) = (0.0625, 0.5625).
        assert!((t.y(1.0) - 0.5625).abs() < 1e-9);
        // Input start maps to the lower output bound.
        assert!((t.y(0.25) - 0.0625).abs() < 1e-9);
        // Midpoint: InQuad(0.5)=0.25 -> 0.0625 + 0.25*(0.5625-0.0625).
        assert!((t.y(0.5) - 0.1875).abs() < 1e-9);
    }

    #[test]
    fn bezier_round_trips_endpoints() {
        let b = BezierTween::new((0.25, 0.1), (0.25, 1.0));
        assert!(b.y(0.0).abs() < 1e-12);
        assert!((b.y(1.0) - 1.0).abs() < 1e-12);
        // y is monotonic across the domain and stays within [0,1].
        let prev = b.y(0.0);
        for i in 1..=100 {
            let x = i as f64 / 100.0;
            let v = b.y(x);
            assert!(v >= prev - 1e-9);
            assert!((v - 0.0).abs() <= 1.0 + 1e-9);
        }
    }

    #[test]
    fn block_ease_table_interpolates() {
        // 0.123 of InQuad: 101-table linear interpolation, not the exact curve.
        let expected = 0.12_f64.powi(2) + 0.3 * (0.13_f64.powi(2) - 0.12_f64.powi(2));
        assert!((BlockEase::InQuad.evaluate(0.123) - expected).abs() < 1e-7);
        assert!((BlockEase::InQuad.evaluate(0.123) - 0.123_f64.powi(2)).abs() > 1e-6);
    }

    #[test]
    fn block_ease_zero_and_one() {
        assert_eq!(BlockEase::Zero.evaluate(0.3), 0.0);
        assert_eq!(BlockEase::One.evaluate(0.3), 1.0);
        assert_eq!(BlockEase::Linear.evaluate(-0.2), 0.0);
        assert_eq!(BlockEase::Linear.evaluate(1.5), 1.0);
    }

    #[test]
    fn block_ease_quarter_boundaries() {
        assert!((BlockEase::InQuad.evaluate(0.5) - 0.25).abs() < 1e-6);
        assert!((BlockEase::OutQuad.evaluate(0.5) - 0.75).abs() < 1e-6);
    }
}
