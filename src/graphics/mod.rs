mod headline;
#[cfg(unix)]
mod probe;
mod raster;

use std::{
    collections::VecDeque,
    env,
    io::{self, Write},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use crossterm::{cursor::MoveTo, event::KeyEvent, queue, terminal::window_size};
use ratatui::layout::Rect;

use crate::ui::{
    Headline,
    charts::{CellStyle, Plot},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CellPixels {
    width: u16,
    height: u16,
}

impl CellPixels {
    fn from_tty() -> Option<Self> {
        let size = window_size().ok()?;
        let width = size.width.checked_div(size.columns)?;
        let height = size.height.checked_div(size.rows)?;
        (width > 0 && height > 0).then_some(Self { width, height })
    }
}

pub(crate) struct Graphics {
    supported: bool,
    pixels: Option<CellPixels>,
    base_image: Placement,
    cursor_image: Placement,
    base: Option<(Plot, CellPixels)>,
    cursor: Option<raster::CursorImage>,
    text_scaling: bool,
    headline: Option<Headline>,
    pub(crate) cell_style: CellStyle,
}

impl Graphics {
    /// Run before Crossterm subscribes so no other reader consumes the capability reply.
    pub(crate) fn start() -> (Self, VecDeque<KeyEvent>) {
        let choice = env::var("HASHVAULT_TUI_GRAPHICS").unwrap_or_default();
        let pid = std::process::id();
        let mut graphics = Self {
            supported: false,
            pixels: None,
            base_image: Placement::new(pid | 0x4000_0000, 1),
            cursor_image: Placement::new(pid | 0x8000_0000, 2),
            base: None,
            cursor: None,
            text_scaling: false,
            headline: None,
            cell_style: if choice == "ascii" {
                CellStyle::Ascii
            } else {
                CellStyle::Braille
            },
        };
        let mut keys = VecDeque::new();
        #[cfg(unix)]
        if choice != "cell"
            && choice != "ascii"
            && env::var("TERM").as_deref() == Ok("xterm-kitty")
            && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        {
            let reply = probe::query(graphics.base_image.number);
            graphics.pixels = reply.pixels.or_else(CellPixels::from_tty);
            graphics.supported = reply.supported && graphics.pixels.is_some();
            graphics.text_scaling = reply.text_scaling;
            keys = reply.keys;
        }
        (graphics, keys)
    }

    pub(crate) fn restore_headline(&mut self) -> io::Result<()> {
        if let Some(previous) = self.headline.take() {
            headline::paint(&mut io::stdout().lock(), &previous, false)?;
        }
        Ok(())
    }

    pub(crate) fn show_headline(&mut self, headline: Option<Headline>) -> io::Result<()> {
        if self.text_scaling {
            if let Some(headline) = headline {
                headline::paint(&mut io::stdout().lock(), &headline, true)?;
                self.headline = Some(headline);
            }
        }
        Ok(())
    }

    pub(crate) fn discard_headline(&mut self) -> bool {
        self.headline.take().is_some()
    }

    pub(crate) fn sync(&mut self, plot: Option<Plot>) {
        if !self.supported {
            return;
        }
        let Some((plot, pixels)) = plot.zip(CellPixels::from_tty().or(self.pixels)) else {
            self.clear();
            return;
        };
        let mut output = io::stdout().lock();
        if self.paint(&mut output, plot, pixels).is_err() {
            // The full cell chart is already present, including after encoding or transport errors.
            let _ = self.delete(&mut output).and(output.flush());
            self.supported = false;
        }
    }

    pub(crate) fn clear(&mut self) {
        let mut output = io::stdout().lock();
        let _ = self.delete(&mut output).and(output.flush());
    }

    fn paint(
        &mut self,
        output: &mut impl Write,
        mut plot: Plot,
        pixels: CellPixels,
    ) -> io::Result<()> {
        let width = plot.area.width.checked_mul(pixels.width).unwrap_or(0);
        let height = plot.area.height.checked_mul(pixels.height).unwrap_or(0);
        if width == 0 || height == 0 || u32::from(width) * u32::from(height) > 1_000_000 {
            return self.delete(output).and(output.flush());
        }
        let cursor = raster::CursorImage::project(&plot, width, height);
        plot.selected = None;
        let base_changed = !self
            .base
            .as_ref()
            .is_some_and(|(current, size)| current == &plot && *size == pixels);
        if base_changed {
            let png = raster::encode(&plot, width, height)?;
            self.delete(output)?;
            self.base_image.upload(output, plot.area, &png)?;
            self.base = Some((plot, pixels));
        }
        let cursor_changed = self.cursor != cursor;
        if cursor_changed {
            self.cursor_image.delete(output)?;
            if let Some(cursor) = &cursor {
                self.cursor_image
                    .upload(output, cursor.area, &cursor.encode()?)?;
            }
            self.cursor = cursor;
        }
        if base_changed || cursor_changed {
            output.flush()?;
        }
        Ok(())
    }

    fn delete(&mut self, output: &mut impl Write) -> io::Result<()> {
        self.base = None;
        self.cursor = None;
        let cursor = self.cursor_image.delete(output);
        cursor.and(self.base_image.delete(output))
    }
}

struct Placement {
    number: u32,
    z: u8,
    may_have_image: bool,
}

impl Placement {
    fn new(number: u32, z: u8) -> Self {
        Self {
            number,
            z,
            may_have_image: false,
        }
    }

    fn upload(&mut self, output: &mut impl Write, area: Rect, png: &[u8]) -> io::Result<()> {
        let encoded = STANDARD.encode(png);
        self.may_have_image = true;
        queue!(output, MoveTo(area.x, area.y))?;
        let chunks = encoded.as_bytes().chunks(4096);
        let count = chunks.len();
        for (index, chunk) in chunks.enumerate() {
            let more = u8::from(index + 1 < count);
            if index == 0 {
                write!(
                    output,
                    "\x1b_Ga=T,f=100,t=d,I={},q=2,C=1,z={},c={},r={},m={more};",
                    self.number, self.z, area.width, area.height,
                )?;
            } else {
                write!(output, "\x1b_Gm={more};")?;
            }
            output.write_all(chunk)?;
            output.write_all(b"\x1b\\")?;
        }
        Ok(())
    }

    fn delete(&mut self, output: &mut impl Write) -> io::Result<()> {
        if self.may_have_image {
            write!(output, "\x1b_Ga=d,d=N,I={},q=2\x1b\\", self.number)?;
            output.flush()?;
            self.may_have_image = false;
        }
        Ok(())
    }
}

impl Drop for Graphics {
    fn drop(&mut self) {
        self.clear();
    }
}
