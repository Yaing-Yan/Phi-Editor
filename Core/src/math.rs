//! Small 2D math primitives shared by the chart model and evaluation.
//!
//! These deliberately avoid external math crates so the core builds on any
//! target (iOS arm64, Linux host, CI) with no platform-specific dependencies.

/// A 2D vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub fn new(x: f64, y: f64) -> Self {
        Vec2 { x, y }
    }

    pub fn len(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn dot(&self, o: Vec2) -> f64 {
        self.x * o.x + self.y * o.y
    }

    pub fn lerp(a: Vec2, b: Vec2, t: f64) -> Vec2 {
        Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}

impl std::ops::Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, s: f64) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }
}

impl std::ops::Mul<Vec2> for Vec2 {
    type Output = Vec2;
    fn mul(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x * o.x, self.y * o.y)
    }
}

impl std::ops::Div<f64> for Vec2 {
    type Output = Vec2;
    fn div(self, s: f64) -> Vec2 {
        Vec2::new(self.x / s, self.y / s)
    }
}

impl From<(f64, f64)> for Vec2 {
    fn from((x, y): (f64, f64)) -> Self {
        Vec2::new(x, y)
    }
}

/// An RGBA color. Values are in the normalised `0.0..=1.0` range so that
/// animation and shader uniforms use one representation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Color {
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const TRANSPARENT: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    pub fn new(r: f64, g: f64, b: f64, a: f64) -> Self {
        Color { r, g, b, a }
    }

    /// Build from 8-bit RGB components, as used by RPE color events.
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Color::new(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0)
    }

    /// Component-wise multiply (texture colour × tint colour).
    pub fn mul(&self, o: Color) -> Color {
        Color::new(self.r * o.r, self.g * o.g, self.b * o.b, self.a * o.a)
    }
}

/// A 3x3 column-major affine matrix (`T * R * S` convention, matching the
/// reference runtime's block-area transform composition).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [f64; 9],
}

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3 {
        m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    };

    pub fn identity() -> Self {
        Mat3::IDENTITY
    }

    pub fn translation(v: Vec2) -> Self {
        Mat3 {
            m: [1.0, 0.0, v.x, 0.0, 1.0, v.y, 0.0, 0.0, 1.0],
        }
    }

    /// Rotation by `radians`, counter-clockwise.
    pub fn rotation(radians: f64) -> Self {
        let (s, c) = radians.sin_cos();
        Mat3 {
            m: [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn scale(sx: f64, sy: f64) -> Self {
        Mat3 {
            m: [sx, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn mul(&self, o: Mat3) -> Mat3 {
        let a = &self.m;
        let b = &o.m;
        Mat3 {
            m: [
                a[0] * b[0] + a[1] * b[3] + a[2] * b[6],
                a[0] * b[1] + a[1] * b[4] + a[2] * b[7],
                a[0] * b[2] + a[1] * b[5] + a[2] * b[8],
                a[3] * b[0] + a[4] * b[3] + a[5] * b[6],
                a[3] * b[1] + a[4] * b[4] + a[5] * b[7],
                a[3] * b[2] + a[4] * b[5] + a[5] * b[8],
                a[6] * b[0] + a[7] * b[3] + a[8] * b[6],
                a[6] * b[1] + a[7] * b[4] + a[8] * b[7],
                a[6] * b[2] + a[7] * b[5] + a[8] * b[8],
            ],
        }
    }

    pub fn transform_point(&self, p: Vec2) -> Vec2 {
        let m = &self.m;
        Vec2::new(m[0] * p.x + m[1] * p.y + m[2], m[3] * p.x + m[4] * p.y + m[5])
    }

    /// Inverse, or `None` when the matrix is singular.
    pub fn try_inverse(&self) -> Option<Mat3> {
        let m = &self.m;
        let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6]) + m[2] * (m[3] * m[7] - m[4] * m[6]);
        if det.abs() < 1e-12 {
            return None;
        }
        let inv = 1.0 / det;
        let c00 = (m[4] * m[8] - m[5] * m[7]) * inv;
        let c01 = (m[2] * m[7] - m[1] * m[8]) * inv;
        let c02 = (m[1] * m[5] - m[2] * m[4]) * inv;
        let c10 = (m[5] * m[6] - m[3] * m[8]) * inv;
        let c11 = (m[0] * m[8] - m[2] * m[6]) * inv;
        let c12 = (m[2] * m[3] - m[0] * m[5]) * inv;
        let c20 = (m[3] * m[7] - m[4] * m[6]) * inv;
        let c21 = (m[1] * m[6] - m[0] * m[7]) * inv;
        let c22 = (m[0] * m[4] - m[1] * m[3]) * inv;
        Some(Mat3 {
            m: [c00, c01, c02, c10, c11, c12, c20, c21, c22],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_inverse_roundtrips() {
        let m = Mat3::translation(Vec2::new(1.0, -2.0))
            .mul(Mat3::rotation(0.7))
            .mul(Mat3::scale(2.0, 0.5));
        let inv = m.try_inverse().unwrap();
        let p = Vec2::new(3.0, 4.0);
        let back = inv.transform_point(m.transform_point(p));
        assert!((back.x - p.x).abs() < 1e-4);
        assert!((back.y - p.y).abs() < 1e-4);
    }

    #[test]
    fn singular_matrix_has_no_inverse() {
        assert!(Mat3::scale(0.0, 1.0).try_inverse().is_none());
    }
}
