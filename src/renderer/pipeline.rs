use crate::{
    clipping::clip_segment,
    geometry::{Mesh, Vertex},
    math::{Mat4, Vec3, Vec4},
    viewport::Viewport,
};

use super::{
    framebuffer::Framebuffer,
    rasterizer::{RasterPoint, draw_line},
};

const MIN_CLIP_W: f32 = 1e-6;

pub(super) fn render_wireframe(
    mesh: &Mesh,
    mvp_matrix: Mat4,
    viewport: Viewport,
    framebuffer: &mut Framebuffer,
    transformed_vertices: &mut Vec<Vec4>,
    color: u32,
) {
    transform_vertices(mesh.vertices(), mvp_matrix, transformed_vertices);

    let indices = mesh.indices();

    for triangle in indices.chunks_exact(3) {
        let a = transformed_vertices[triangle[0] as usize];
        let b = transformed_vertices[triangle[1] as usize];
        let c = transformed_vertices[triangle[2] as usize];

        draw_clipped_edge(a, b, viewport, framebuffer, color);
        draw_clipped_edge(b, c, viewport, framebuffer, color);
        draw_clipped_edge(c, a, viewport, framebuffer, color);
    }
}

fn transform_vertices(vertices: &[Vertex], mvp: Mat4, output: &mut Vec<Vec4>) {
    output.clear();
    output.reserve(vertices.len());

    for vertex in vertices {
        let local_position = vertex.position();

        let clip_position = mvp * local_position.extend(1.0);

        output.push(clip_position);
    }
}

fn draw_clipped_edge(
    start: Vec4,
    end: Vec4,
    viewport: Viewport,
    framebuffer: &mut Framebuffer,
    color: u32,
) {
    let Some((clipped_start, clipped_end)) = clip_segment(start, end) else {
        return;
    };

    let Some(start) = clip_to_screen(clipped_start, viewport) else {
        return;
    };

    let Some(end) = clip_to_screen(clipped_end, viewport) else {
        return;
    };

    draw_line(framebuffer, start, end, color);
}

fn clip_to_screen(position: Vec4, viewport: Viewport) -> Option<RasterPoint> {
    let ndc = clip_to_ndc(position)?;

    let screen = viewport.ndc_to_screen(ndc);
    if !screen.is_finite() {
        return None;
    }

    let max_x = viewport.width() as i32 - 1;
    let max_y = viewport.height() as i32 - 1;

    let x = (screen.x().round() as i32).clamp(0, max_x);
    let y = (screen.y().round() as i32).clamp(0, max_y);

    Some(RasterPoint { x, y })
}

fn clip_to_ndc(position: Vec4) -> Option<Vec3> {
    let w = position.w();

    if !position.is_finite() || w <= MIN_CLIP_W {
        return None;
    }

    let inv_w = 1.0 / w;
    let ndc = position.truncate() * inv_w;

    ndc.is_finite().then_some(ndc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec2;

    mod transform_vertices {
        use super::*;

        #[test]
        fn preserves_vertex_count() {
            let vertices = [
                create_vertex(Vec3::new(1.0, 2.0, 3.0)),
                create_vertex(Vec3::new(4.0, 5.0, 6.0)),
                create_vertex(Vec3::new(7.0, 8.0, 9.0)),
            ];

            let mut output = Vec::new();

            transform_vertices(&vertices, Mat4::IDENTITY, &mut output);

            assert_eq!(output.len(), vertices.len());
        }

        #[test]
        fn preserves_vertex_oredr() {
            let vertices = [
                create_vertex(Vec3::new(1.0, 2.0, 3.0)),
                create_vertex(Vec3::new(4.0, 5.0, 6.0)),
                create_vertex(Vec3::new(7.0, 8.0, 9.0)),
            ];

            let mut output = Vec::new();

            transform_vertices(&vertices, Mat4::IDENTITY, &mut output);

            for (got, want) in output.iter().zip(&vertices) {
                assert_eq!(got, &want.position().extend(1.0));
            }
        }

        #[test]
        fn clears_output() {
            let vertices = [create_vertex(Vec3::new(1.0, 2.0, 3.0))];

            let mut output = vec![Vec4::ZERO, Vec4::ZERO, Vec4::ZERO];

            transform_vertices(&vertices, Mat4::IDENTITY, &mut output);

            assert_eq!(output.len(), vertices.len());
        }

        #[test]
        fn handles_empty_input() {
            let mut output = vec![Vec4::ZERO];

            transform_vertices(&[], Mat4::IDENTITY, &mut output);

            assert!(output.is_empty());
        }

        #[test]
        fn applies_mvp_matrix() {
            let vertices = [
                create_vertex(Vec3::new(1.0, 2.0, 3.0)),
                create_vertex(Vec3::new(4.0, 5.0, 6.0)),
                create_vertex(Vec3::new(7.0, 8.0, 9.0)),
            ];

            let mut output = Vec::new();

            transform_vertices(&vertices, Mat4::IDENTITY * 2.0, &mut output);

            assert_eq!(output.len(), vertices.len());

            for (got, want) in output.iter().zip(&vertices) {
                assert_eq!(*got, want.position().extend(1.0) * 2.0);
            }
        }
    }

    mod clip_to_ndc {
        use super::*;

        #[test]
        fn divides_by_w() {
            let position = Vec4::new(4.0, 6.0, 8.0, 2.0);
            let want = Vec3::new(2.0, 3.0, 4.0);

            let got = clip_to_ndc(position).expect("should return Some");

            assert_eq!(got, want);
        }

        #[test]
        fn rejects_non_finite_position() {
            let position = Vec4::new(f32::NAN, 2.0, 3.0, 1.0);

            let result = clip_to_ndc(position);

            assert!(result.is_none(), "should return None, got {result:?}");
        }

        #[test]
        fn rejects_invalid_w() {
            let cases = [
                ("zero w", 0.0),
                ("negative w", -1.0),
                ("w below minimum", MIN_CLIP_W * 0.5),
                ("w at minimum", MIN_CLIP_W),
            ];

            for (name, w) in cases {
                let position = Vec4::new(1.0, 2.0, 3.0, w);

                let result = clip_to_ndc(position);

                assert!(
                    result.is_none(),
                    "[{name}] should return None, got {result:?}"
                );
            }
        }

        #[test]
        fn rejects_overflow_after_division() {
            let position = Vec4::new(f32::MAX, 2.0, 3.0, MIN_CLIP_W);

            let result = clip_to_ndc(position);

            assert!(result.is_none(), "should return None, got {result:?}");
        }
    }

    mod clip_to_screen {
        use super::*;

        #[test]
        fn maps_valid_coordinates() {
            let viewport = Viewport::new(100, 80).unwrap();

            let cases = [
                (
                    "origin to viewport center",
                    Vec4::new(0.0, 0.0, 0.5, 1.0),
                    RasterPoint::new(50, 40),
                ),
                (
                    "top left corner",
                    Vec4::new(-1.0, 1.0, 0.0, 1.0),
                    RasterPoint::new(0, 0),
                ),
                (
                    "bottom right corner",
                    Vec4::new(1.0, -1.0, 0.0, 1.0),
                    RasterPoint::new(99, 79),
                ),
                (
                    "coordinates below viewport bounds",
                    Vec4::new(-2.0, 2.0, 0.0, 1.0),
                    RasterPoint::new(0, 0),
                ),
                (
                    "coordinates above viewport bounds",
                    Vec4::new(2.0, -2.0, 0.0, 1.0),
                    RasterPoint::new(99, 79),
                ),
            ];

            for (name, position, want) in cases {
                let got = clip_to_screen(position, viewport)
                    .unwrap_or_else(|| panic!("[{name}] returned None"));

                assert_eq!(got, want, "[{name}] RasterPoint mismatch");
            }
        }

        #[test]
        fn reject_invalid_coordinates() {
            let viewport = Viewport::new(100, 80).unwrap();

            let cases = [
                ("zero w", Vec4::new(1.0, 2.0, 3.0, 0.0)),
                (
                    "non-finite screen coordinates",
                    Vec4::new(f32::MAX, 2.0, 3.0, 1.0),
                ),
            ];

            for (name, position) in cases {
                let result = clip_to_screen(position, viewport);

                assert_eq!(result, None, "[{name}]");
            }
        }
    }

    fn create_vertex(position: Vec3) -> Vertex {
        Vertex::new(position, Vec3::ZERO, Vec2::ZERO)
    }
}
