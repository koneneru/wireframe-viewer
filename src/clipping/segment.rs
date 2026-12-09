use crate::math::Vec4;

use super::plane::Frustum;

/// Clips a homogenous line segment against the view frustum.
///
/// Returns `None` when the segment is completely outside the clipping volume
/// or when its coordinates are invalid.
pub fn clip_segment(p0: Vec4, p1: Vec4) -> Option<(Vec4, Vec4)> {
    if !p0.is_finite() || !p1.is_finite() {
        return None;
    }

    let direction = p1 - p0;

    let mut t0 = 0.0_f32;
    let mut t1 = 1.0_f32;

    for plane in Frustum::PLANES {
        let d0 = plane.signed_distance(p0);
        let d1 = plane.signed_distance(p1);

        if !d0.is_finite() || !d1.is_finite() {
            return None;
        }

        if d0 < 0.0 && d1 < 0.0 {
            return None;
        }

        if d0 >= 0.0 && d1 >= 0.0 {
            continue;
        }

        let t = plane.intersection_parameter(p0, p1)?;

        if d0 < 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }

        if t0 > t1 {
            return None;
        }
    }

    let clipped_p0 = p0 + direction * t0;
    let clipped_p1 = p0 + direction * t1;

    if !clipped_p0.is_finite() || !clipped_p1.is_finite() {
        return None;
    }

    Some((clipped_p0, clipped_p1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec4;

    #[test]
    fn rejects_non_finite_segments() {
        let cases = [
            (
                "start point is infinite",
                Vec4::new(f32::INFINITY, -0.5, -0.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "end point is NaN",
                Vec4::new(-0.5, -0.5, -0.5, 1.0),
                Vec4::new(f32::NAN, 0.5, 0.5, 1.0),
            ),
        ];

        for (name, start, end) in cases {
            let result = clip_segment(start, end);

            assert!(
                result.is_none(),
                "[{name}] should remove segment, but got {result:?}",
            );
        }
    }

    #[test]
    fn rejects_overflowed_signed_distance() {
        let cases = [
            (
                "start point overflows signed_distance",
                Vec4::new(f32::MAX, -0.5, -0.5, f32::MAX),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "end point overflows signed_distance",
                Vec4::new(-0.5, -0.5, -0.5, -0.5),
                Vec4::new(f32::MAX, 0.5, 0.5, f32::MAX),
            ),
        ];

        for (name, start, end) in cases {
            let result = clip_segment(start, end);

            assert!(
                result.is_none(),
                "[{name}] should return None due to overflow, but got, {result:?}",
            );
        }
    }

    #[test]
    fn removes_fully_outside_segment() {
        let cases = [
            (
                "segment outside left bound",
                Vec4::new(-2.0, -0.5, -0.5, 1.0),
                Vec4::new(-1.5, 0.5, 0.5, 1.0),
            ),
            (
                "segment outside right bound",
                Vec4::new(1.5, -0.5, -0.5, 1.0),
                Vec4::new(2.0, 0.5, 0.5, 1.0),
            ),
            (
                "segment outside bottom bound",
                Vec4::new(-0.5, -2.0, -0.5, 1.0),
                Vec4::new(0.5, -1.5, 0.5, 1.0),
            ),
            (
                "segment outside top bound",
                Vec4::new(-0.5, 1.5, -0.5, 1.0),
                Vec4::new(0.5, 2.0, 0.5, 1.0),
            ),
            (
                "segment outside near bound",
                Vec4::new(-0.5, -0.5, -2.0, 1.0),
                Vec4::new(0.5, 0.5, -1.5, 1.0),
            ),
            (
                "segment outside far bound",
                Vec4::new(-0.5, -0.5, 1.5, 1.0),
                Vec4::new(0.5, 0.5, 2.0, 1.0),
            ),
        ];

        for (name, start, end) in cases {
            let result = clip_segment(start, end);

            assert!(
                result.is_none(),
                "[{name}] should remove segment, but got {result:?}",
            );
        }
    }

    #[test]
    fn keeps_fully_visible_segment() {
        let cases = [
            (
                "inside frustum",
                Vec4::new(-0.5, -0.5, -0.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "point on frustum boundary",
                Vec4::new(-1.0, -0.5, -0.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "both points on same frustum boundary",
                Vec4::new(-1.0, -0.5, -0.5, 1.0),
                Vec4::new(-1.0, 0.5, 0.5, 1.0),
            ),
        ];

        for (name, start, end) in cases {
            let (clipped_start, clipped_end) = clip_segment(start, end)
                .unwrap_or_else(|| panic!("[{name}] should return segment"));

            assert_eq!(clipped_start, start, "[{name}]: start position mismatch");

            assert_eq!(clipped_end, end, "[{name}]: end position mismatch");
        }
    }

    #[test]
    fn clips_segment_at_each_frustum_plane() {
        let cases = [
            (
                "crosses left plane",
                Vec4::new(-1.5, -0.5, -0.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "crosses right plane",
                Vec4::new(0.5, -0.5, -0.5, 1.0),
                Vec4::new(1.5, 0.5, 0.5, 1.0),
            ),
            (
                "crosses bottom plane",
                Vec4::new(-0.5, -1.5, -0.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "crosses top plane",
                Vec4::new(-0.5, -0.5, -0.5, 1.0),
                Vec4::new(0.5, 1.5, 0.5, 1.0),
            ),
            (
                "crosses near plane",
                Vec4::new(-0.5, -0.5, -1.5, 1.0),
                Vec4::new(0.5, 0.5, 0.5, 1.0),
            ),
            (
                "crosses far plane",
                Vec4::new(-0.5, -0.5, 0.5, 1.0),
                Vec4::new(0.5, 0.5, 1.5, 1.0),
            ),
        ];

        for (name, start, end) in cases {
            let clipped = clip_segment(start, end).unwrap_or_else(|| {
                panic!("[{name}] should return segment, but got None");
            });

            assert_inside_frustum(clipped, name);
        }
    }

    #[test]
    fn computes_clipped_segment_endpoints() {
        const EPSILON: f32 = 1e-6;

        let cases = [
            (
                "axial start clip",
                Vec4::new(-2.0, 0.0, 0.0, 1.0),
                Vec4::new(0.5, 0.0, 0.0, 1.0),
                Vec4::new(-1.0, 0.0, 0.0, 1.0),
                Vec4::new(0.5, 0.0, 0.0, 1.0),
            ),
            (
                "diagonal end clip",
                Vec4::new(0.0, 0.0, 0.0, 1.0),
                Vec4::new(2.0, 4.0, 0.0, 2.0),
                Vec4::new(0.0, 0.0, 0.0, 1.0),
                Vec4::new(2.0 / 3.0, 4.0 / 3.0, 0.0, 4.0 / 3.0),
            ),
        ];

        for (name, start, end, want_start, want_end) in cases {
            let (clipped_start, clipped_end) = clip_segment(start, end)
                .unwrap_or_else(|| panic!("[{name}] segment should intersect frustum"));

            assert_vec4_approx_eq(
                clipped_start,
                want_start,
                EPSILON,
                &format!("{name}: clipped_start"),
            );

            assert_vec4_approx_eq(
                clipped_end,
                want_end,
                EPSILON,
                &format!("{name}: clipped_end"),
            );
        }
    }

    fn assert_inside_frustum(segment: (Vec4, Vec4), ctx: &str) {
        let prefix = if ctx.is_empty() {
            String::new()
        } else {
            format!("[{ctx}]")
        };

        assert!(
            Frustum::contains(segment.0),
            "{prefix} start point is outside frustum"
        );
        assert!(
            Frustum::contains(segment.1),
            "{prefix} end point is outside frustum"
        );
    }

    fn assert_vec4_approx_eq(got: Vec4, want: Vec4, eps: f32, ctx: &str) {
        let prefix = if ctx.is_empty() {
            String::new()
        } else {
            format!("[{ctx}]")
        };

        assert!(
            approx_eq(got.x(), want.x(), eps)
                && approx_eq(got.y(), want.y(), eps)
                && approx_eq(got.z(), want.z(), eps)
                && approx_eq(got.w(), want.w(), eps),
            "{prefix} Vec4 mismatch (eps = {eps:e}):\n  got: {got:?}\n want: {want:?}",
        );
    }

    fn approx_eq(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }
}
