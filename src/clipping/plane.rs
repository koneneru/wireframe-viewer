use crate::math::Vec4;

/// Represents a homogenous clipping plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ClipPlane {
    Left,
    Right,
    Bottom,
    Top,
    Near,
    Far,
}

impl ClipPlane {
    /// Returns the signed distance from a clip-space point to this plane.
    ///
    /// Non-negative values represent points inside or on the plane.
    #[inline]
    pub(super) fn signed_distance(self, point: Vec4) -> f32 {
        match self {
            Self::Left => point.x() + point.w(),
            Self::Right => point.w() - point.x(),
            Self::Bottom => point.y() + point.w(),
            Self::Top => point.w() - point.y(),
            Self::Near => point.z() + point.w(),
            Self::Far => point.w() - point.z(),
        }
    }

    /// Returns the intersection parameter of an edge with this plane.
    ///
    /// The caller must provide endpoints on opposite sides of the plane.
    pub(super) fn intersection_parameter(self, v0: Vec4, v1: Vec4) -> Option<f32> {
        let d0 = self.signed_distance(v0);
        let d1 = self.signed_distance(v1);

        let denominator = d0 - d1;
        if !denominator.is_finite() || denominator == 0.0 {
            return None;
        }

        let t = d0 / denominator;
        if !t.is_finite() || !(0.0..=1.0).contains(&t) {
            return None;
        }

        Some(t)
    }

    /// Checks whether a point is inside this clipping half-space.
    #[inline]
    pub(super) fn contains(self, point: Vec4) -> bool {
        self.signed_distance(point) >= 0.0
    }
}

/// Represents the homogeneous clip-space volume.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Frustum;

impl Frustum {
    pub(super) const PLANES: [ClipPlane; 6] = [
        ClipPlane::Left,
        ClipPlane::Right,
        ClipPlane::Bottom,
        ClipPlane::Top,
        ClipPlane::Near,
        ClipPlane::Far,
    ];

    /// Checks whether a point is inside the complete clipping volume.
    pub(super) fn contains(point: Vec4) -> bool {
        point.is_finite() && Self::PLANES.iter().all(|p| p.contains(point))
    }
}
