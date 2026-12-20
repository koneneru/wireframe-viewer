//! CPU-side framebuffer storage.

/// Errors returned when creating or resizing a framebuffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramebufferError {
    /// Framebuffer dimensions must both be greater than zero.
    InvalidDimensions,

    /// Framebuffer dimensions exceed the supported coordinate range.
    DimensionsTooLarge,

    /// The framebuffer pixel count cannot be represented as `usize`.
    SizeOverflow,
}

/// A contiguous CPU-side pixel buffer.
///
/// Each pixel is stored as a `u32` in `0x00RRGGBB` format.
/// The first pixel represents the top-left corner of the framebuffer.
///
/// The framebuffer owns its pixel storage and does not depends on a windowing
/// or presentation library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
}

impl Framebuffer {
    /// Creates a framebuffer with the requested dimensions,
    ///
    /// All pixels are initialized to zero.
    ///
    /// # Errors
    ///
    /// Returns [`FramebufferError::InvalidDimensions`] if either dimensions
    /// is zero.
    ///
    /// Returns [`FramebufferError::DimensionsTooLarge`] if a dimension
    /// exceeds the supportes screen-coordinate range.
    ///
    /// Returns [`FramebufferError::SizeOverflow`] if the pixel count cannot
    /// be represented as `usize`.
    pub fn new(width: u32, height: u32) -> Result<Self, FramebufferError> {
        if width == 0 || height == 0 {
            return Err(FramebufferError::InvalidDimensions);
        }

        if width > i32::MAX as u32 || height > i32::MAX as u32 {
            return Err(FramebufferError::DimensionsTooLarge);
        }

        let size = (width as usize)
            .checked_mul(height as usize)
            .ok_or(FramebufferError::SizeOverflow)?;

        Ok(Self {
            width,
            height,
            pixels: vec![0; size],
        })
    }

    /// Returns the framebuffer width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the framebuffer height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Returns the pixel buffer as an immutable slice.
    ///
    /// Pixels are stored in row-major order, starting at the top-left corner.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Returns the pixel buffer as a mutable slice.
    ///
    /// Pixels are stored in row-major order, starting at the top-left corner.
    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    /// Fills the framebuffer with `color`.
    ///
    /// Pixels are stored in row-major order, starting at the top-left corner.
    pub fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    /// Writes a pixel at the specified screen coordinates.
    ///
    /// Coordinates outside the framebuffer are ignored.
    ///
    /// The color must be encoded as `0x00RRGGBB`.
    pub fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 {
            return;
        }

        let x = x as u32;
        let y = y as u32;

        if x >= self.width || y >= self.height {
            return;
        }

        let index = (y as usize) * (self.width as usize) + (x as usize);

        self.pixels[index] = color;
    }

    /// Returns the pixel at the specified screen coordinates.
    ///
    /// Returns `None` if the coordinates are outside the framebuffer.
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let index = (y as usize) * (self.width as usize) + (x as usize);

        Some(self.pixels[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod new {
        use super::*;

        #[test]
        fn accepts_valid_dimensions() {
            let cases = [
                ("square buffer", 4, 4),
                ("landscape buffer", 8, 2),
                ("portrait buffer", 2, 8),
                ("minimal buffer", 1, 1),
            ];

            for (name, width, height) in cases {
                let framebuffer = create_framebuffer(width, height, name);

                let got_width = framebuffer.width();
                let got_height = framebuffer.height();

                assert_eq!(
                    got_width, width,
                    "[{name}] invalid framebffer width: got {got_width}, want {width}"
                );
                assert_eq!(
                    got_height, height,
                    "[{name}] invalid framebffer height: got {got_height}, want {height}"
                );
            }
        }

        #[test]
        fn initializes_all_pixels_with_zero() {
            let cases = [
                ("square buffer", 4, 4),
                ("landscape buffer", 8, 2),
                ("portrait buffer", 2, 8),
                ("minimal buffer", 1, 1),
            ];

            for (name, width, height) in cases {
                let framebuffer = create_framebuffer(width, height, name);

                let pixels = framebuffer.pixels();
                let pixels_len = pixels.len();

                let want_len = (width as usize) * (height as usize);
                let want = vec![0; want_len];

                assert!(
                    pixels_len == want_len,
                    "[{name}] pixel buffer length mismatch: got {pixels_len}, want {want_len}"
                );

                assert_eq!(pixels, want, "[{name}] buffer is not zero-initialized");
            }
        }

        #[test]
        fn rejects_invalid_dimensions() {
            let cases = [
                ("zero width", 0, 10, FramebufferError::InvalidDimensions),
                ("zero height", 10, 0, FramebufferError::InvalidDimensions),
                (
                    "both zero dimensions",
                    0,
                    0,
                    FramebufferError::InvalidDimensions,
                ),
                (
                    "width exceeding i32 max",
                    (i32::MAX as u32) + 1,
                    1,
                    FramebufferError::DimensionsTooLarge,
                ),
                (
                    "height exceeding i32 max",
                    1,
                    (i32::MAX as u32) + 1,
                    FramebufferError::DimensionsTooLarge,
                ),
            ];

            for (name, width, height, want_err) in cases {
                let err = Framebuffer::new(width, height)
                    .expect_err(&format!("[{name}] should return error"));

                assert_eq!(
                    err, want_err,
                    "[{name}] error mismatch: got {err:?}, want {want_err:?}"
                );
            }
        }
    }

    mod clear {
        use super::*;

        #[test]
        fn fills_buffer_with_color() {
            let width = 4;
            let height = 3;
            let color = 0x0000FF00;

            let mut framebuffer = create_framebuffer(width, height, "");

            framebuffer.clear(color);

            assert_eq!(
                framebuffer.pixels(),
                vec![color; (width as usize) * (height as usize)]
            );
        }

        #[test]
        fn overwrites_previous_pixel_values() {
            let width = 4;
            let height = 3;
            let color = 0x00000000;

            let mut framebuffer = create_framebuffer(width, height, "");

            framebuffer.pixels_mut().fill(0x00FFFFFF);
            framebuffer.clear(color);

            assert_eq!(
                framebuffer.pixels(),
                vec![color; (width as usize) * (height as usize)]
            );
        }

        #[test]
        fn accepts_zero_color() {
            let width = 4;
            let height = 3;

            let mut framebuffer = create_framebuffer(width, height, "");

            framebuffer.clear(0);

            assert_eq!(
                framebuffer.pixels(),
                vec![0; (width as usize) * (height as usize)]
            );
        }
    }

    mod set_pixel {
        use super::*;

        const WIDTH: usize = 4;
        const HEIGHT: usize = 3;
        const SIZE: usize = WIDTH * HEIGHT;
        const DEFAULT_COLOR: u32 = 0;

        #[test]
        fn updates_correct_pixel() {
            let cases = [
                ("common pixel", 1, 1),
                ("first pixel", 0, 0),
                ("last pixel", (WIDTH - 1) as i32, (HEIGHT - 1) as i32),
            ];

            let mut want = vec![DEFAULT_COLOR; SIZE];

            for (name, x, y) in cases {
                let mut framebuffer = create_framebuffer(WIDTH as u32, HEIGHT as u32, name);

                want.fill(DEFAULT_COLOR);
                want[y as usize * WIDTH + x as usize] = 0x00FF0000;

                framebuffer.set_pixel(x, y, 0x00FF0000);

                assert_eq!(framebuffer.pixels(), want, "[{name}] buffer mismatch");
            }
        }

        #[test]
        fn ignores_invalid_coordinates() {
            let want = vec![0; SIZE];

            let cases = [
                ("negative x", -1, 0),
                ("negative y", 0, -1),
                ("x out of bounds", WIDTH as i32, 0),
                ("y out of bounds", 0, HEIGHT as i32),
            ];

            for (name, x, y) in cases {
                let mut framebuffer = create_framebuffer(WIDTH as u32, HEIGHT as u32, name);

                framebuffer.set_pixel(x, y, 0x00FF0000);

                assert_eq!(framebuffer.pixels(), want, "[{name}] buffer was modified")
            }
        }
    }

    mod get_pixel {
        use super::*;

        #[test]
        fn returns_correct_pixel() {
            let mut framebuffer = create_framebuffer(4, 3, "");

            framebuffer.set_pixel(1, 1, 0x00FF0000);

            assert_eq!(
                framebuffer.get_pixel(1, 1),
                Some(0x00FF0000),
                "pixel mismatch"
            );
        }

        #[test]
        fn returns_none_on_invalid_coordinates() {
            const WIDTH: usize = 4;
            const HEIGHT: usize = 3;

            let cases = [
                ("x out of bounds", WIDTH as u32, 0),
                ("y out of bounds", 0, HEIGHT as u32),
                (
                    "both coordinates out of bounds",
                    WIDTH as u32,
                    HEIGHT as u32,
                ),
            ];

            let framebuffer = create_framebuffer(WIDTH as u32, HEIGHT as u32, "");

            for (name, x, y) in cases {
                assert!(
                    framebuffer.get_pixel(x, y).is_none(),
                    "[{name}] expected None"
                );
            }
        }
    }

    mod clone {
        use crate::renderer::framebuffer::tests::create_framebuffer;

        #[test]
        fn creates_independent_framebuffer() {
            let mut original = create_framebuffer(2, 2, "");
            let mut cloned = original.clone();

            assert_eq!(
                original.pixels(),
                cloned.pixels(),
                " cloned buffer differs from original"
            );

            original.set_pixel(0, 0, 0x000000FF);
            cloned.set_pixel(1, 1, 0x00FF0000);

            assert_eq!(
                original.pixels(),
                &[0x000000FF, 0, 0, 0],
                "original buffer corrupted"
            );
            assert_eq!(
                cloned.pixels(),
                &[0, 0, 0, 0x00FF0000],
                "cloned buffer corrupted"
            );
        }
    }

    fn create_framebuffer(width: u32, height: u32, ctx: &str) -> Framebuffer {
        let prefix = if ctx.is_empty() {
            String::new()
        } else {
            format!("[{ctx}]")
        };

        Framebuffer::new(width, height).unwrap_or_else(|err| {
            panic!("{prefix} failed to create framebuffer ({width}x{height}): {err:?}")
        })
    }
}
