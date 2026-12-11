use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::math::Vec3;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0);

    pub const X: Self = Self::new(1.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0);

    pub const fn x(self) -> f32 {
        self.x
    }

    pub const fn y(self) -> f32 {
        self.y
    }

    /// Extends this vector with an additional component.
    ///
    /// The new component is appended as the last coordinate.
    ///
    /// # Examples
    ///
    /// ```
    /// let vector = Vec2::new(1.0, 2.0);
    /// let extended = vector.extend(3.0);
    ///
    /// assert_eq!(extended, Vec3::new(1.0, 2.0, 3.0));
    /// ```
    #[inline]
    pub const fn extend(self, z: f32) -> Vec3 {
        Vec3::new(self.x, self.y, z)
    }

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn is_zero(self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// Lineary interpoletes between this vector and `other`.
    ///
    /// The interpolation parameter is not clamped, so values outside the range
    /// `[0.0, 1.0]` perform extrapolation.
    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self * (1.0 - t) + other * t
    }

    pub fn try_normalize(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let scale = self.abs().max_component();
        if scale == 0.0 {
            return None;
        }

        let scaled = self / scale;
        let len = scaled.length();

        Some(scaled / len)
    }

    // Helpers

    fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    fn max_component(self) -> f32 {
        self.x.max(self.y)
    }
}

// Vector addition

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

// Vector subtraction

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

// Scalar multiplication

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

// Scalar division

impl Div<f32> for Vec2 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl DivAssign<f32> for Vec2 {
    fn div_assign(&mut self, rhs: f32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

// Negation

impl Neg for Vec2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

// Scalar multiplication from the left

impl Mul<Vec2> for f32 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Self::Output {
        rhs * self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn new() {
        let v = Vec2::new(1.0, 2.0);

        assert_eq!(v.x(), 1.0);
        assert_eq!(v.y(), 2.0);
    }

    #[test]
    fn dot() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, 4.0);

        assert_eq!(a.dot(b), 11.0);
    }

    #[test]
    fn length() {
        let v = Vec2::new(3.0, 4.0);

        assert_eq!(v.length(), 5.0);
        assert_eq!(v.length_squared(), 25.0);
    }

    #[test]
    fn lerp_interpolates_correctly() {
        let v0 = Vec2::new(2.0, 4.0);
        let v1 = Vec2::new(10.0, 12.0);

        let cases = [
            ("at v0", 0.0, Vec2::new(2.0, 4.0)),
            ("at v1", 1.0, Vec2::new(10.0, 12.0)),
            ("midpoint", 0.5, Vec2::new(6.0, 8.0)),
            ("extrapolate below v0", -0.5, Vec2::new(-2.0, 0.0)),
            ("extrapolate above v1", 1.5, Vec2::new(14.0, 16.0)),
        ];

        for (name, t, want) in cases {
            assert_eq!(v0.lerp(v1, t), want, "Test case '{name}' failed, t = {t}");
        }
    }

    #[test]
    fn lerp_handles_identical_vectors() {
        let v = Vec2::new(5.0, -3.0);

        assert_eq!(v.lerp(v, 0.0), v);
        assert_eq!(v.lerp(v, 0.5), v);
        assert_eq!(v.lerp(v, 1.0), v);
    }

    #[test]
    fn try_normalize() {
        struct TestCase {
            name: &'static str,
            input: Vec2,
            expected: Option<Vec2>,
        }

        let test_cases = [
            TestCase {
                name: "normal vector",
                input: Vec2::new(3.0, 4.0),
                expected: Some(Vec2::new(0.6, 0.8)),
            },
            TestCase {
                name: "zero vector",
                input: Vec2::ZERO,
                expected: None,
            },
            TestCase {
                name: "infinite vector",
                input: Vec2::new(f32::INFINITY, f32::INFINITY),
                expected: None,
            },
        ];

        for tc in test_cases.iter() {
            let result = tc.input.try_normalize();

            match (result, tc.expected) {
                (Some(r), Some(e)) => {
                    assert!(
                        approx_eq(r.x(), e.x()) && approx_eq(r.y(), e.y()),
                        "Test case '{}' failed: expected {:?}, got {:?}",
                        tc.name,
                        e,
                        r
                    );
                }
                (None, None) => {}
                (result, expected) => panic!(
                    "Test case '{}' failed: expected {:?}, got {:?}",
                    tc.name, expected, result
                ),
            }
        }
    }

    #[test]
    fn is_zero() {
        struct TestCase {
            name: &'static str,
            input: Vec2,
            expected: bool,
        }

        let test_cases = [
            TestCase {
                name: "zero vector",
                input: Vec2::ZERO,
                expected: true,
            },
            TestCase {
                name: "negative zero",
                input: Vec2::new(-0.0, 0.0),
                expected: true,
            },
            TestCase {
                name: "non-zero vector",
                input: Vec2::new(1.0, 2.0),
                expected: false,
            },
            TestCase {
                name: "non-zero X component",
                input: Vec2::new(-1.0, 0.0),
                expected: false,
            },
            TestCase {
                name: "non-zero Y component",
                input: Vec2::new(0.0, -1.0),
                expected: false,
            },
        ];

        for tc in test_cases.iter() {
            assert_eq!(
                tc.input.is_zero(),
                tc.expected,
                "Test case '{}' failed",
                tc.name
            );
        }
    }

    #[test]
    fn is_finite() {
        struct TestCase {
            name: &'static str,
            input: Vec2,
            expected: bool,
        }

        let test_cases = [
            TestCase {
                name: "zero vector",
                input: Vec2::ZERO,
                expected: true,
            },
            TestCase {
                name: "finite vector",
                input: Vec2::new(1.0, -2.0),
                expected: true,
            },
            TestCase {
                name: "positive infinity",
                input: Vec2::new(f32::INFINITY, 0.0),
                expected: false,
            },
            TestCase {
                name: "negative infinity",
                input: Vec2::new(0.0, f32::NEG_INFINITY),
                expected: false,
            },
            TestCase {
                name: "NaN",
                input: Vec2::new(f32::NAN, 2.0),
                expected: false,
            },
        ];

        for tc in test_cases {
            assert_eq!(
                tc.input.is_finite(),
                tc.expected,
                "Test case '{}' failed",
                tc.name
            );
        }
    }

    #[test]
    fn extend_appends_component() {
        let vec = Vec2::new(1.0, 2.0);

        assert_eq!(vec.extend(3.0), Vec3::new(1.0, 2.0, 3.0))
    }

    #[test]
    fn add() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, 4.0);

        assert_eq!(a + b, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn sub() {
        let a = Vec2::new(5.0, 7.0);
        let b = Vec2::new(2.0, 3.0);

        assert_eq!(a - b, Vec2::new(3.0, 4.0));
    }

    #[test]
    fn mul_scalar() {
        let v = Vec2::new(2.0, 3.0);
        let scalar = 2.0;

        assert_eq!(v * scalar, Vec2::new(4.0, 6.0));
        assert_eq!(scalar * v, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn div_scalar() {
        let v = Vec2::new(4.0, 6.0);
        let scalar = 2.0;

        assert_eq!(v / scalar, Vec2::new(2.0, 3.0));
    }

    #[test]
    fn add_assign() {
        let mut v = Vec2::new(1.0, 2.0);
        v += Vec2::new(3.0, 4.0);

        assert_eq!(v, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn sub_assign() {
        let mut v = Vec2::new(5.0, 7.0);
        v -= Vec2::new(2.0, 3.0);

        assert_eq!(v, Vec2::new(3.0, 4.0));
    }
    #[test]
    fn mul_assign() {
        let mut v = Vec2::new(2.0, 3.0);
        v *= 2.0;

        assert_eq!(v, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn div_assign() {
        let mut v = Vec2::new(4.0, 6.0);
        v /= 2.0;

        assert_eq!(v, Vec2::new(2.0, 3.0));
    }

    #[test]
    fn negation() {
        let v = Vec2::new(1.0, -2.0);

        assert_eq!(-v, Vec2::new(-1.0, 2.0));
    }

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < EPSILON
    }
}
