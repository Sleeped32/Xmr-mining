use std::io;

use ratatui::layout::Rect;

use crate::ui::charts::{Plot, stroke};

const INK: [u8; 3] = [11, 17, 26];
const GRID: [u8; 3] = [38, 54, 71];
const WHITE: [u8; 3] = [237, 243, 247];

pub(super) fn encode(plot: &Plot, width: u16, height: u16) -> io::Result<Vec<u8>> {
    let mut image = Raster {
        width: i32::from(width),
        height: i32::from(height),
        rgb: INK.repeat(usize::from(width) * usize::from(height)),
    };
    let color = if plot.local {
        [121, 220, 228]
    } else {
        [255, 170, 108]
    };

    for (_, value) in plot.ticks() {
        let y = plot.y_at(value, height);
        for x in 0..image.width {
            image.blend(x, y, GRID, 1.0);
        }
    }
    for ts in plot.time_grid() {
        let x = plot.x_at(ts, width);
        for y in 0..image.height {
            image.blend(x, y, GRID, 0.75);
        }
    }

    for segment in &plot.segments {
        for pair in segment.windows(2) {
            let (x1, y1) = plot.project(pair[0], width, height);
            let (x2, y2) = plot.project(pair[1], width, height);
            if x2 > x1 {
                for x in x1..x2 {
                    let top = y1 + (x - x1) * (y2 - y1) / (x2 - x1);
                    for y in top..=plot.y_at(0, height) {
                        let fade = 1.0 - y as f32 / image.height as f32;
                        image.blend(x, y, color, 0.06 + 0.46 * fade);
                    }
                }
            }
        }
    }

    for segment in &plot.segments {
        if let Some(&first) = segment.first() {
            let (mut x, mut y) = plot.project(first, width, height);
            if segment.len() == 1 {
                image.dot(x, y, color, 3.0);
            }
            for &next in &segment[1..] {
                let target = plot.project(next, width, height);
                stroke((x, y), target, |px, py| image.dot(px, py, color, 1.2));
                (x, y) = target;
            }
        }
    }

    encode_png(width, height, png::ColorType::Rgb, &image.rgb)
}

#[derive(PartialEq, Eq)]
pub(super) struct CursorImage {
    pub(super) area: Rect,
    width: u16,
    height: u16,
    x: i32,
    y: i32,
}

impl CursorImage {
    pub(super) fn project(plot: &Plot, width: u16, height: u16) -> Option<Self> {
        let (x, y) = plot.project(plot.selected?, width, height);
        let cell_width = width / plot.area.width;
        let margin = 4;
        let left_cell = (x - margin).max(0) as u16 / cell_width;
        let right_cell = (x + margin).min(i32::from(width - 1)) as u16 / cell_width;
        let columns = right_cell - left_cell + 1;
        Some(Self {
            area: Rect::new(
                plot.area.x + left_cell,
                plot.area.y,
                columns,
                plot.area.height,
            ),
            width: columns * cell_width,
            height,
            x: x - i32::from(left_cell * cell_width),
            y,
        })
    }

    pub(super) fn encode(&self) -> io::Result<Vec<u8>> {
        let mut rgba = Vec::with_capacity(usize::from(self.width) * usize::from(self.height) * 4);
        for y in 0..i32::from(self.height) {
            for x in 0..i32::from(self.width) {
                let dx = x - self.x;
                let dy = y - self.y;
                if dx.abs() > 4 || dy.abs() > 4 {
                    let opacity = if dx == 0 { 87 } else { 0 };
                    rgba.extend_from_slice(&[WHITE[0], WHITE[1], WHITE[2], opacity]);
                    continue;
                }
                let distance = ((dx * dx + dy * dy) as f32).sqrt();
                let marker = (3.8 - distance).clamp(0.0, 1.0);
                let center = (2.1 - distance).clamp(0.0, 1.0);
                let alpha = marker.max(if dx == 0 { 0.34 } else { 0.0 });
                for (outer, inner) in WHITE.into_iter().zip(INK) {
                    rgba.push(
                        (f32::from(outer) * (1.0 - center) + f32::from(inner) * center).round()
                            as u8,
                    );
                }
                rgba.push((alpha * 255.0).round() as u8);
            }
        }
        encode_png(self.width, self.height, png::ColorType::Rgba, &rgba)
    }
}

fn encode_png(
    width: u16,
    height: u16,
    color: png::ColorType,
    pixels: &[u8],
) -> io::Result<Vec<u8>> {
    let mut result = Vec::new();
    let mut encoder = png::Encoder::new(&mut result, width.into(), height.into());
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    {
        let mut writer = encoder.write_header().map_err(io::Error::other)?;
        writer.write_image_data(pixels).map_err(io::Error::other)?;
        writer.finish().map_err(io::Error::other)?;
    }
    Ok(result)
}

struct Raster {
    width: i32,
    height: i32,
    rgb: Vec<u8>,
}

impl Raster {
    fn blend(&mut self, x: i32, y: i32, color: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let index = ((y * self.width + x) * 3) as usize;
        for (old, new) in self.rgb[index..index + 3].iter_mut().zip(color) {
            *old = (f32::from(*old) * (1.0 - alpha) + f32::from(new) * alpha).round() as u8;
        }
    }

    fn dot(&mut self, x: i32, y: i32, color: [u8; 3], radius: f32) {
        let span = radius.ceil() as i32;
        for dy in -span..=span {
            for dx in -span..=span {
                let distance = ((dx * dx + dy * dy) as f32).sqrt();
                let alpha = (radius + 0.4 - distance).clamp(0.0, 1.0);
                if alpha > 0.0 {
                    self.blend(x + dx, y + dy, color, alpha);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_png_has_a_transparent_background_and_a_visible_marker() {
        let image = CursorImage {
            area: Rect::new(0, 0, 2, 1),
            width: 16,
            height: 18,
            x: 7,
            y: 8,
        };
        let png = image.encode().unwrap();
        let mut reader = png::Decoder::new(png.as_slice()).read_info().unwrap();
        let mut decoded = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut decoded).unwrap();
        assert_eq!(
            (frame.width, frame.height, frame.color_type),
            (16, 18, png::ColorType::Rgba)
        );
        let opacity = |x: usize, y: usize| decoded[(y * 16 + x) * 4 + 3];
        assert_eq!(opacity(0, 0), 0);
        assert_eq!(opacity(7, 0), 87);
        assert_eq!(opacity(7, 8), 255);
    }
}
