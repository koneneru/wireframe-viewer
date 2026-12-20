use super::framebuffer::Framebuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterPoint {
    pub x: i32,
    pub y: i32,
}

impl RasterPoint {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

pub(crate) fn draw_line(
    framebuffer: &mut Framebuffer,
    start: RasterPoint,
    end: RasterPoint,
    color: u32,
) {
    let mut x0 = start.x;
    let mut y0 = start.y;

    let x1 = end.x;
    let y1 = end.y;

    let dx = (i64::from(x1) - i64::from(x0)).abs();
    let dy = (i64::from(y1) - i64::from(y0)).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut error = dx - dy;

    loop {
        framebuffer.set_pixel(x0, y0, color);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let doubled_error = error * 2;

        if doubled_error > -dy {
            error -= dy;
            x0 += sx;
        }

        if doubled_error < dx {
            error += dx;
            y0 += sy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod draw_line {
        use super::*;

        const WIDTH: u32 = 8;
        const HEIGHT: u32 = 8;
        const COLOR: u32 = 0x00FF0000;
        const BACKGROUND: u32 = 0;

        #[test]
        fn updates_framebufer() {
            let cases = [
                (
                    "horizontal left to right",
                    RasterPoint::new(1, 2),
                    RasterPoint::new(5, 2),
                    vec![(1, 2), (2, 2), (3, 2), (4, 2), (5, 2)],
                ),
                (
                    "hotizontal right to left",
                    RasterPoint::new(5, 2),
                    RasterPoint::new(1, 2),
                    vec![(1, 2), (2, 2), (3, 2), (4, 2), (5, 2)],
                ),
                (
                    "vertical top to bottom",
                    RasterPoint::new(3, 1),
                    RasterPoint::new(3, 5),
                    vec![(3, 1), (3, 2), (3, 3), (3, 4), (3, 5)],
                ),
                (
                    "vertical bottom to top",
                    RasterPoint::new(3, 5),
                    RasterPoint::new(3, 1),
                    vec![(3, 1), (3, 2), (3, 3), (3, 4), (3, 5)],
                ),
                (
                    "diagonal bottom left to top right",
                    RasterPoint::new(1, 1),
                    RasterPoint::new(4, 4),
                    vec![(1, 1), (2, 2), (3, 3), (4, 4)],
                ),
                (
                    "diagonal top right to botom left",
                    RasterPoint::new(4, 4),
                    RasterPoint::new(1, 1),
                    vec![(1, 1), (2, 2), (3, 3), (4, 4)],
                ),
                (
                    "diagonal bottom right to top left",
                    RasterPoint::new(4, 1),
                    RasterPoint::new(1, 4),
                    vec![(4, 1), (3, 2), (2, 3), (1, 4)],
                ),
                (
                    "diagonal top left to bottom right",
                    RasterPoint::new(1, 4),
                    RasterPoint::new(4, 1),
                    vec![(4, 1), (3, 2), (2, 3), (1, 4)],
                ),
                (
                    "single point",
                    RasterPoint::new(3, 3),
                    RasterPoint::new(3, 3),
                    vec![(3, 3)],
                ),
                (
                    "steep slope",
                    RasterPoint::new(2, 1),
                    RasterPoint::new(4, 6),
                    vec![(2, 1), (2, 2), (3, 3), (3, 4), (4, 5), (4, 6)],
                ),
                (
                    "shallow slope",
                    RasterPoint::new(1, 2),
                    RasterPoint::new(6, 4),
                    vec![(1, 2), (2, 2), (3, 3), (4, 3), (5, 4), (6, 4)],
                ),
                (
                    "partially outside framebuffer",
                    RasterPoint::new(-2, 3),
                    RasterPoint::new(3, 3),
                    vec![(0, 3), (1, 3), (2, 3), (3, 3)],
                ),
                (
                    "fully outside framebuffer",
                    RasterPoint::new(-3, -3),
                    RasterPoint::new(-3, -3),
                    vec![],
                ),
            ];

            for (name, start, end, points) in cases {
                let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT).unwrap_or_else(|err| {
                    panic!("[{name}] failed to create framebuffer ({WIDTH}x{HEIGHT}): {err:?}")
                });

                draw_line(&mut framebuffer, start, end, COLOR);

                assert_eq!(
                    framebuffer.pixels(),
                    expected_pixels(&points),
                    "[{name}] line mismatch"
                );
            }
        }

        fn expected_pixels(points: &[(u32, u32)]) -> Vec<u32> {
            let mut pixels = vec![BACKGROUND; (WIDTH * HEIGHT) as usize];

            for &(x, y) in points {
                pixels[(y * WIDTH + x) as usize] = COLOR;
            }

            pixels
        }
    }
}
