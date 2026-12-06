use std::io;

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
    for fraction in 1..=3 {
        let x = image.width * fraction / 4;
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

    if let Some(point) = plot.selected {
        let (x, y) = plot.project(point, width, height);
        for row in 0..image.height {
            image.blend(x, row, WHITE, 0.34);
        }
        image.dot(x, y, WHITE, 3.4);
        image.dot(x, y, INK, 1.7);
    }

    let mut result = Vec::new();
    let mut encoder = png::Encoder::new(&mut result, width.into(), height.into());
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    {
        let mut writer = encoder.write_header().map_err(io::Error::other)?;
        writer
            .write_image_data(&image.rgb)
            .map_err(io::Error::other)?;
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
