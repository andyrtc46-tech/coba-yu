//! Video frame buffer and software alpha compositor.

/// RGBA8 color pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Self = Self::rgba(0, 0, 0, 255);
    pub const WHITE: Self = Self::rgba(255, 255, 255, 255);
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Contiguous RGBA8 video frame stored in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl RgbaFrame {
    pub fn new(width: u32, height: u32, fill: Color) -> Self {
        let pixel_count = (width as usize).saturating_mul(height as usize);
        let mut data = Vec::with_capacity(pixel_count * 4);
        for _ in 0..pixel_count {
            data.extend_from_slice(&[fill.r, fill.g, fill.b, fill.a]);
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn clear(&mut self, fill: Color) {
        for px in self.data.as_chunks_mut::<4>().0 {
            px[0] = fill.r;
            px[1] = fill.g;
            px[2] = fill.b;
            px[3] = fill.a;
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        self.data[idx] = color.r;
        self.data[idx + 1] = color.g;
        self.data[idx + 2] = color.b;
        self.data[idx + 3] = color.a;
    }

    #[inline]
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some(Color {
            r: self.data[idx],
            g: self.data[idx + 1],
            b: self.data[idx + 2],
            a: self.data[idx + 3],
        })
    }

    /// Blends `src` onto `self` at `(dst_x, dst_y)` with global `opacity` (0.0..=1.0).
    pub fn blit_alpha(&mut self, src: &RgbaFrame, dst_x: i32, dst_y: i32, opacity: f32) {
        let opacity = opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }

        for sy in 0..src.height {
            let dy = dst_y + sy as i32;
            if dy < 0 || dy >= self.height as i32 {
                continue;
            }
            for sx in 0..src.width {
                let dx = dst_x + sx as i32;
                if dx < 0 || dx >= self.width as i32 {
                    continue;
                }
                let s_idx = ((sy as usize) * (src.width as usize) + (sx as usize)) * 4;
                let d_idx = ((dy as usize) * (self.width as usize) + (dx as usize)) * 4;

                let sa = (src.data[s_idx + 3] as f32 / 255.0) * opacity;
                let inv = 1.0 - sa;

                self.data[d_idx] = (src.data[s_idx] as f32 * sa + self.data[d_idx] as f32 * inv)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                self.data[d_idx + 1] = (src.data[s_idx + 1] as f32 * sa
                    + self.data[d_idx + 1] as f32 * inv)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                self.data[d_idx + 2] = (src.data[s_idx + 2] as f32 * sa
                    + self.data[d_idx + 2] as f32 * inv)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let da = sa + (self.data[d_idx + 3] as f32 / 255.0) * inv;
                self.data[d_idx + 3] = (da * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Software compositor that renders a scene onto a canvas frame.
pub struct Compositor {
    canvas: RgbaFrame,
    background: Color,
}

impl Compositor {
    pub fn new(width: u32, height: u32, background: Color) -> Self {
        Self {
            canvas: RgbaFrame::new(width, height, background),
            background,
        }
    }

    pub fn render_scene(&mut self, scene: &crate::scene::Scene, frame_index: u64) -> &RgbaFrame {
        self.canvas.clear(self.background);
        for item in scene.items_sorted() {
            if !item.visible || item.transform.opacity <= 0.0 {
                continue;
            }
            let mut src_frame = item.source.render(frame_index);
            for filter in &item.filters {
                src_frame = filter.apply(src_frame);
            }
            self.canvas.blit_alpha(
                &src_frame,
                item.transform.x,
                item.transform.y,
                item.transform.opacity,
            );
        }
        &self.canvas
    }

    pub fn width(&self) -> u32 {
        self.canvas.width
    }

    pub fn height(&self) -> u32 {
        self.canvas.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blit_alpha_half_opacity() {
        let mut dst = RgbaFrame::new(2, 2, Color::rgba(0, 0, 200, 255));
        let src = RgbaFrame::new(1, 1, Color::rgba(200, 0, 0, 255));
        dst.blit_alpha(&src, 1, 1, 0.5);

        let px = dst.get_pixel(1, 1).unwrap();
        assert_eq!(px.r, 100);
        assert_eq!(px.g, 0);
        assert_eq!(px.b, 100);
        assert_eq!(px.a, 255);
    }
}
