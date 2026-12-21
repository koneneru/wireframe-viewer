use std::{error::Error, fmt};

use softbuffer::SoftBufferError;
use winit::error::{EventLoopError, OsError};

use crate::{
    camera::{CameraError, ProjectionError},
    renderer::{FramebufferError, RenderError},
    viewport::ViewportError,
};

/// Errors returned by the application layer.
#[derive(Debug)]
pub enum ApplicationError {
    EventLoop(EventLoopError),
    Window(OsError),
    Surface(SoftBufferError),

    Camera(CameraError),
    Projection(ProjectionError),
    Viewport(ViewportError),
    Framebuffer(FramebufferError),
    Render(RenderError),

    PixelBufferSizeMismatch { expected: usize, actual: usize },
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EventLoop(error) => {
                write!(f, "Event loop error: {error}")
            }
            Self::Window(error) => {
                write!(f, "Window error: {error}")
            }
            Self::Surface(error) => {
                write!(f, "Surface error: {error}")
            }
            Self::Camera(error) => {
                write!(f, "Camera error: {error:?}")
            }
            Self::Projection(error) => {
                write!(f, "Projection error: {error:?}")
            }
            Self::Viewport(error) => {
                write!(f, "Viewport error: {error:?}")
            }
            Self::Framebuffer(error) => {
                write!(f, "Framebuffer error: {error:?}")
            }
            Self::Render(error) => {
                write!(f, "Render error: {error:?}")
            }
            Self::PixelBufferSizeMismatch { expected, actual } => {
                write!(
                    f,
                    "Pixel buffer size mismatch: \
                    expected {expected}, got {actual}"
                )
            }
        }
    }
}

impl Error for ApplicationError {}

impl From<EventLoopError> for ApplicationError {
    fn from(error: EventLoopError) -> Self {
        Self::EventLoop(error)
    }
}

impl From<OsError> for ApplicationError {
    fn from(error: OsError) -> Self {
        Self::Window(error)
    }
}

impl From<SoftBufferError> for ApplicationError {
    fn from(error: SoftBufferError) -> Self {
        Self::Surface(error)
    }
}

impl From<CameraError> for ApplicationError {
    fn from(error: CameraError) -> Self {
        Self::Camera(error)
    }
}

impl From<ProjectionError> for ApplicationError {
    fn from(error: ProjectionError) -> Self {
        Self::Projection(error)
    }
}

impl From<ViewportError> for ApplicationError {
    fn from(error: ViewportError) -> Self {
        Self::Viewport(error)
    }
}

impl From<FramebufferError> for ApplicationError {
    fn from(error: FramebufferError) -> Self {
        Self::Framebuffer(error)
    }
}

impl From<RenderError> for ApplicationError {
    fn from(error: RenderError) -> Self {
        Self::Render(error)
    }
}
