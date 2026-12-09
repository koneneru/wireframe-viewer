use crate::math::Vec4;

mod plane;
mod segment;
mod triangle;

pub use segment::clip_segment;
pub use triangle::clip_triangle;

/// Defines a vertex that can be interpolated during clipping.
pub trait ClipVertex: Copy {
    /// Returns the homogenous clip-space position.
    fn clip_position(self) -> Vec4;

    /// Interpolates all vertex attributes.
    fn interpolate(self, other: Self, t: f32) -> Self;
}
