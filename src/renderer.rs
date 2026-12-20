//! CPU-based software rendering.
//!
//! The renderer transforms scene geometry into screen-space primitives and
//! rasterizes them into a [`Framebuffer`].
//!
//! This module does not depend on windowing or presentation libraries.
//! The application is responsible for presenting the framebuffer pixels.

mod framebuffer;
mod pipeline;
mod rasterizer;

pub use framebuffer::{Framebuffer, FramebufferError};

use crate::{camera::Camera, math::Vec4, scene::Scene, viewport::Viewport};

/// Errors returned by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderError {
    /// The framebuffer and viewport dimensions do not match.
    ///
    /// Rendering requires both objects to describe the same screen area.
    FramebufferViewportMismatch,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RenderMode {
    #[default]
    Wireframe,
    // Solid,
    // SolidWireframe,
}

/// Renders a 3D scene into a CPU-side pixel buffer.
///
/// `Renderer` owns the framebuffer anr reuses internal working memory between
/// frames. It does not own the scene, camera, or viewport.
///
/// The renderer is independent of any windowing or presentation backend.
///
/// # Examples
///
/// ```no_run
/// # use crate::{
/// #   camera::Camera,
/// #   renderer::Renderer,
/// #   scene::Scene,
/// #   viewport::Viewport,
/// # };
/// # fn example (
/// #   scene: &Scene,
/// #   camera: &Camera,
/// #   viewport: &Viewport,
/// # ) -> Result<(), Box<dyn std::error::Error>> {
/// let mut renderer = Renderer::new(viewport.width(), viewport.height())?;
///
/// renderer.render(scene, camera, viewport)?;
///
/// let pixels = renderer.framebuffer().pixels();
/// // Present `pixels` using the application's windowing layer.
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Renderer {
    framebuffer: Framebuffer,
    transformed_vertices: Vec<Vec4>,
    render_mode: RenderMode,
    clear_color: u32,
    wireframe_color: u32,
}

impl Renderer {
    /// Creates a renderer with a framebuffer of the given dimensions.
    ///
    /// # Errors
    ///
    /// Returns [`FramebufferError`] if the dimensions are invalid or cannot
    /// be represented by the framebuffer implementation.
    pub fn new(width: u32, height: u32) -> Result<Self, FramebufferError> {
        Ok(Self {
            framebuffer: Framebuffer::new(width, height)?,
            transformed_vertices: Vec::new(),
            render_mode: RenderMode::default(),
            clear_color: 0xFF202020,
            wireframe_color: 0xFFFFFFFF,
        })
    }

    /// Returns an immutable reference to the framebuffer.
    pub fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    /// Returns a mutable reference to the framebuffer.
    ///
    /// This allows the application to inspect or modify pixels after rendering.
    pub fn framebufer_mut(&mut self) -> &mut Framebuffer {
        &mut self.framebuffer
    }

    pub const fn render_mode(&self) -> RenderMode {
        self.render_mode
    }

    pub fn set_render_mode(&mut self, mode: RenderMode) {
        self.render_mode = mode;
    }

    /// Sets the color used to clear the framebuffer before each frame.
    ///
    /// The color must be encoded as `0xAARRGGBB`.
    pub fn set_clear_color(&mut self, color: u32) {
        self.clear_color = color;
    }

    /// Sets the color used to rasterize wireframe edges.
    ///
    /// The color must be encoded as `0xARRGGBB`.
    pub fn set_wireframe_color(&mut self, color: u32) {
        self.wireframe_color = color;
    }

    /// Recreates the framebuffer with the requested dimensions.
    ///
    /// If the dimensions are invalid, the existing framebuffer is preserved.
    ///
    /// # Errors
    ///
    /// Returns [`FramebufferError`] if the requested dimensions are invalid
    /// or cannot be represented by the framebuffer implementation.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), FramebufferError> {
        if self.framebuffer.width() == width && self.framebuffer.height() == height {
            return Ok(());
        }

        let new_framebuffer = Framebuffer::new(width, height)?;

        self.framebuffer = new_framebuffer;

        Ok(())
    }

    /// The framebuffer is cleared before each frame. Object transformations
    /// are combined with the camera view-projection matrix. Geometry is
    /// clipped against the view frustum before perspective division and
    /// rasterization.
    ///
    /// The scene, camera, and viewport are borrowed immutably and are not
    /// modified by this operation.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::FramebufferViewportMismatch`] if the viewport
    /// dimensions differ from the framebuffer dimensions.
    pub fn render(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        viewport: &Viewport,
    ) -> Result<(), RenderError> {
        if self.framebuffer.width() != viewport.width()
            || self.framebuffer.height() != viewport.height()
        {
            return Err(RenderError::FramebufferViewportMismatch);
        }

        self.framebuffer.clear(self.clear_color);

        let view_projection = camera.projection_matrix() * camera.view_matrix();
        for object in scene.objects() {
            if !object.is_visible() {
                continue;
            }

            let mvp_matrix = view_projection * object.model_matrix();

            match self.render_mode {
                RenderMode::Wireframe => pipeline::render_wireframe(
                    object.mesh(),
                    mvp_matrix,
                    *viewport,
                    &mut self.framebuffer,
                    &mut self.transformed_vertices,
                    self.wireframe_color,
                ),
                // RenderMode::Solid => pipeline::render_solid(),
                // RenderMode::SolidWireframe => {
                //     pipeline::render_solid();
                //     pipeline::render_wireframe(
                //         object.mesh(),
                //         mvp_matrix,
                //         *viewport,
                //         &mut self.framebuffer,
                //         &mut self.transformed_vertices,
                //         self.wireframe_color,
                //     );
                // }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::{
        camera::Projection,
        geometry::{Mesh, Vertex},
        math::{Angle, Vec2, Vec3},
        scene::SceneObject,
    };

    // use crate::{
    //     camera::{Camera, Projection},
    //     geometry::{Mesh, Vertex},
    //     math::{Angle, Vec2, Vec3},
    //     scene::SceneObject,
    //     viewport::Viewport,
    // };

    use super::*;

    #[test]
    fn renders_triangle_into_framebuffer() {
        let vertices = vec![
            Vertex::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::Z, Vec2::ZERO),
            Vertex::new(Vec3::new(1.0, -1.0, 0.0), Vec3::Z, Vec2::ZERO),
            Vertex::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, Vec2::ZERO),
        ];

        let mesh = Mesh::new(vertices, vec![0, 1, 1, 2, 2, 0]).unwrap();

        let mut scene = Scene::new();

        scene.add_object(SceneObject::new(Rc::new(mesh)));

        let projection =
            Projection::perspective(Angle::from_degrees(60.0), 1.0, 0.1, 100.0).unwrap();

        let camera = Camera::new(Vec3::ZERO, 5.0, Angle::ZERO, Angle::ZERO, projection).unwrap();

        let viewport = Viewport::new(64, 64).unwrap();

        let mut renderer = Renderer::new(64, 64).unwrap();

        renderer.set_clear_color(0xFF000000);
        renderer.set_wireframe_color(0xFFFFFFFF);

        renderer.render(&scene, &camera, &viewport).unwrap();

        let framebuffer = renderer.framebuffer();

        let drawn_pixels = framebuffer
            .pixels()
            .iter()
            .filter(|&&pixel| pixel == 0xFFFFFFFF)
            .count();

        assert!(
            drawn_pixels > 0,
            "Expected the triangle to produce visible pixels"
        );
    }
}
