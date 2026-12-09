use super::ClipVertex;
use super::plane::{ClipPlane, Frustum};

/// A convex triangle clipped by seven planes can produce a most ten vertices.
const MAX_CLIPPED_VERTICES: usize = 10;

/// Clips a triangle against the homogeneous view frustum.
///
/// The resulting tiangles are written to `output`.
/// Existing elements in `output` are erased.
pub fn clip_triangle<V: ClipVertex>(triangle: [V; 3], output: &mut Vec<[V; 3]>) {
    output.clear();

    if triangle.iter().any(|v| !v.clip_position().is_finite()) {
        return;
    }

    let mut buf_0 = FixedBuffer::<V, MAX_CLIPPED_VERTICES>::new(triangle[0]);
    let mut buf_1 = FixedBuffer::<V, MAX_CLIPPED_VERTICES>::new(triangle[0]);

    buf_0.copy_from_slice(&triangle);

    for plane in Frustum::PLANES {
        clip_against_plane(&buf_0.as_slice(), &mut buf_1, plane);

        if buf_1.len() < 3 {
            return;
        }

        buf_0.swap(&mut buf_1);
    }

    triangulate(buf_0.as_slice(), output);
}

/// Clips polygon agains a single plane.
fn clip_against_plane<V: ClipVertex>(
    input: &[V],
    output: &mut FixedBuffer<V, MAX_CLIPPED_VERTICES>,
    plane: ClipPlane,
) {
    output.clear();

    if input.len() < 3 {
        return;
    }

    let mut prev = input[input.len() - 1];
    let mut prev_distance = plane.signed_distance(prev.clip_position());

    if !prev_distance.is_finite() {
        return;
    }

    for &cur in input {
        let cur_distance = plane.signed_distance(cur.clip_position());

        if !cur_distance.is_finite() {
            return;
        }

        let prev_inside = prev_distance >= 0.0;
        let cur_inside = cur_distance >= 0.0;

        match (prev_inside, cur_inside) {
            (true, true) => {
                push_unique(output, cur);
            }

            (true, false) => {
                let Some(t) =
                    plane.intersection_parameter(prev.clip_position(), cur.clip_position())
                else {
                    return;
                };

                push_unique(output, prev.interpolate(cur, t));
            }

            (false, true) => {
                let Some(t) =
                    plane.intersection_parameter(prev.clip_position(), cur.clip_position())
                else {
                    return;
                };

                push_unique(output, prev.interpolate(cur, t));
                push_unique(output, cur);
            }

            (false, false) => {}
        }

        prev = cur;
        prev_distance = cur_distance;
    }

    remove_duplicate_closing_vertex(output);
}

/// Triangulates a convex polygon using a triangle fan.
fn triangulate<V: Copy>(vertices: &[V], output: &mut Vec<[V; 3]>) {
    if vertices.len() < 3 {
        return;
    }

    output.reserve(vertices.len() - 2);

    let first = vertices[0];

    for i in 1..vertices.len() - 1 {
        output.push([first, vertices[i], vertices[i + 1]]);
    }
}

/// Appends a vertex unless its clip-space position matches the last vertex.
#[inline]
fn push_unique<V: ClipVertex>(
    output: &mut FixedBuffer<V, MAX_CLIPPED_VERTICES>,
    vertex: V,
) -> bool {
    let pos = vertex.clip_position();

    if let Some(last) = output.as_slice().last()
        && last.clip_position() == pos
    {
        return true;
    }

    output.push(vertex)
}

/// Removes the final vertex if it duplicates the first vertex.
fn remove_duplicate_closing_vertex<V: ClipVertex, const N: usize>(output: &mut FixedBuffer<V, N>) {
    if output.len() < 2 {
        return;
    }

    let vertices = output.as_slice();

    if vertices[0].clip_position() == vertices[vertices.len() - 1].clip_position() {
        output.pop();
    }
}

/// A fixed-capacity stack buffer backed by an inline array.
struct FixedBuffer<T: Copy, const N: usize> {
    data: [T; N],
    len: usize,
}

impl<T: Copy, const N: usize> FixedBuffer<T, N> {
    fn new(initial: T) -> Self {
        Self {
            data: [initial; N],
            len: 0,
        }
    }

    #[inline]
    fn len(&self) -> usize {
        self.len
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    fn as_slice(&self) -> &[T] {
        &self.data[..self.len]
    }

    #[inline]
    fn clear(&mut self) {
        self.len = 0;
    }

    fn push(&mut self, value: T) -> bool {
        if self.len >= N {
            return false;
        }

        self.data[self.len] = value;
        self.len += 1;

        true
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        self.len -= 1;
        Some(self.data[self.len])
    }

    fn copy_from_slice(&mut self, source: &[T]) -> bool {
        if source.len() > N {
            return false;
        }

        self.data[..source.len()].copy_from_slice(source);
        self.len = source.len();

        true
    }

    #[inline]
    fn swap(&mut self, other: &mut Self) {
        std::mem::swap(self, other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec4;

    #[derive(Debug, Clone, Copy)]
    struct TestVertex {
        position: Vec4,
        attribute: f32,
    }

    impl TestVertex {
        fn new(x: f32, y: f32, z: f32, w: f32, attr: f32) -> Self {
            Self {
                position: Vec4::new(x, y, z, w),
                attribute: attr,
            }
        }
    }

    impl ClipVertex for TestVertex {
        fn clip_position(self) -> Vec4 {
            self.position
        }

        fn interpolate(self, other: Self, t: f32) -> Self {
            Self {
                position: self.position.lerp(other.position, t),
                attribute: self.attribute * (1.0 - t) + other.attribute * t,
            }
        }
    }

    #[test]
    fn keeps_fully_visible_triangle() {
        let cases = [
            (
                "triangle fully inside frustum",
                [
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "one vertex on frustum boundary",
                [
                    TestVertex::new(-1.0, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "one edge on frustum boundary",
                [
                    TestVertex::new(-1.0, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(-1.0, 0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.5, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "two vertices on frustum boundary",
                [
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(-0.5, -0.5, -1.0, 1.0, 1.0),
                    TestVertex::new(1.0, 1.0, 1.0, 1.0, 2.0),
                ],
            ),
            (
                "all vertices on frustum boundary",
                [
                    TestVertex::new(-1.0, -1.0, 1.0, 1.0, 0.0),
                    TestVertex::new(1.0, 1.0, 1.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.0, -1.0, 1.0, 2.0),
                ],
            ),
        ];

        let mut output = Vec::new();

        for (name, triangle) in cases {
            clip_triangle(triangle, &mut output);

            assert_triangle_count(&output, 1, name);

            for i in 0..3 {
                let got = output[0][i].clip_position();
                let want = triangle[i].clip_position();

                assert_eq!(
                    got, want,
                    "[{name}]: vertex position mismatch: got {got:?}, want {want:?}",
                );
            }
        }
    }

    #[test]
    fn removes_fully_outside_triangle() {
        let cases = [
            (
                "triangle outside left plane",
                [
                    TestVertex::new(-2.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(-1.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(-2.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "triangle outside right plane",
                [
                    TestVertex::new(1.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(2.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(2.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "triangle outside bottom plane",
                [
                    TestVertex::new(-0.5, -2.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -2.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, -1.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "triangle outside top plane",
                [
                    TestVertex::new(-0.5, 1.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, 1.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 2.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "triangle outside near plane",
                [
                    TestVertex::new(-0.5, -0.5, -2.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, -2.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, -2.0, 1.0, 2.0),
                ],
            ),
            (
                "triangle outside far plane",
                [
                    TestVertex::new(-0.5, -0.5, 2.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 2.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, 2.0, 1.0, 2.0),
                ],
            ),
        ];

        let mut output = Vec::new();

        for (name, triangle) in cases {
            clip_triangle(triangle, &mut output);

            assert!(
                output.is_empty(),
                "[{name}]: should remove whole triangle, but got {output:?}"
            );
        }
    }

    #[test]
    fn clips_triangle_at_each_frustum_plane() {
        let cases = [
            (
                "crosses left plane",
                [
                    TestVertex::new(-0.5, 0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(-1.5, 0.0, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "crosses right plane",
                [
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, 0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(1.5, 0.0, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "crosses bottom plane",
                [
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, -1.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "crosses top plane",
                [
                    TestVertex::new(-0.5, 0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, 0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 1.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "crosses near plane",
                [
                    TestVertex::new(-0.5, 0.0, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, 0.0, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.0, -1.5, 1.0, 2.0),
                ],
            ),
            (
                "crosses far plane",
                [
                    TestVertex::new(-0.5, 0.0, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, 0.0, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.0, 1.5, 1.0, 2.0),
                ],
            ),
        ];

        let mut output = Vec::new();

        for (name, triangle) in cases {
            clip_triangle(triangle, &mut output);

            assert_triangle_count(&output, 2, name);

            assert_inside_frustum(&output, name);
        }
    }

    #[test]
    fn rejects_non_finite_vertices() {
        let cases = [
            (
                "vertex with infinite position",
                [
                    TestVertex::new(f32::INFINITY, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "vertex with negative infinite position",
                [
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, f32::NEG_INFINITY, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, 0.0, 1.0, 2.0),
                ],
            ),
            (
                "vertex with NaN position",
                [
                    TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
                    TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
                    TestVertex::new(0.0, 0.5, f32::NAN, 1.0, 2.0),
                ],
            ),
        ];

        let mut output = Vec::new();

        for (name, triangle) in cases {
            clip_triangle(triangle, &mut output);

            assert_triangle_count(&output, 0, name);
        }
    }

    #[test]
    fn clears_output_before_clipping() {
        let triangle = [
            TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0),
            TestVertex::new(0.5, -0.5, 0.0, 1.0, 1.0),
            TestVertex::new(0.0, 0.5, 0.0, 1.0, 2.0),
        ];

        let mut output = vec![[triangle[0]; 3]; 4];

        clip_triangle(triangle, &mut output);

        assert_triangle_count(&output, 1, "");
    }

    #[test]
    fn computes_clipped_triangle_vertices() {
        const EPSILON: f32 = 1e-6;

        let v0 = TestVertex::new(-0.5, -0.5, 0.0, 1.0, 0.0);
        let v1 = TestVertex::new(-0.5, 0.5, 0.0, 1.0, 1.0);
        let v2 = TestVertex::new(2.5, 0.0, 0.0, 1.0, 2.0);

        let mut output = Vec::new();
        clip_triangle([v0, v1, v2], &mut output);

        assert_triangle_count(&output, 2, "");

        let want_p02 = TestVertex::new(1.0, -0.25, 0.0, 1.0, 1.0);
        let want_p12 = TestVertex::new(1.0, 0.25, 0.0, 1.0, 1.5);

        let want_vertices = [v0, v1, want_p02, want_p12];
        for want in want_vertices {
            let found = output
                .iter()
                .flat_map(|t| t.iter())
                .any(|got| vertex_approx_eq(*got, want, EPSILON));

            assert!(
                found,
                "expected vertex {want:?} (eps = {EPSILON}) was not found in output: {output:?}"
            );
        }
    }

    fn assert_triangle_count(triangles: &[[TestVertex; 3]], want: usize, ctx: &str) {
        let prefix = if ctx.is_empty() {
            String::new()
        } else {
            format!("[{ctx}]")
        };

        let got = triangles.len();
        assert!(
            got == want,
            "{prefix} unexpected number of output triangles: got {got}, want {want}\n Triangles: {triangles:?}"
        );
    }

    fn assert_inside_frustum(triangles: &[[TestVertex; 3]], ctx: &str) {
        let prefix = if ctx.is_empty() {
            String::new()
        } else {
            format!("[{ctx}]")
        };

        for triangle in triangles {
            for vertex in triangle {
                assert!(
                    Frustum::contains(vertex.position),
                    "{prefix} vertex is outside frustum: {:?}",
                    vertex.position
                );
            }
        }
    }

    fn vertex_approx_eq(got: TestVertex, want: TestVertex, eps: f32) -> bool {
        approx_eq(got.position.x(), want.position.x(), eps)
            && approx_eq(got.position.y(), want.position.y(), eps)
            && approx_eq(got.position.z(), want.position.z(), eps)
            && approx_eq(got.position.w(), want.position.w(), eps)
            && approx_eq(got.attribute, want.attribute, eps)
    }

    fn approx_eq(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }
}
