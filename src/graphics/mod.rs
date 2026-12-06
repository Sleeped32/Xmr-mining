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
    number: u32,
    active: Option<(Plot, CellPixels)>,
    may_have_image: bool,
    text_scaling: bool,
    headline: Option<Headline>,
    pub(crate) cell_style: CellStyle,
}

impl Graphics {
    /// Run before Crossterm subscribes so no other reader consumes the capability reply.
    pub(crate) fn start() -> (Self, VecDeque<KeyEvent>) {
        let choice = env::var("HASHVAULT_TUI_GRAPHICS").unwrap_or_default();
        let mut graphics = Self {
            supported: false,
            pixels: None,
            number: std::process::id() | 0x4000_0000,
            active: None,
            may_have_image: false,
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
            let reply = probe::query(graphics.number);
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
        if self
            .active
            .as_ref()
            .is_some_and(|(current, size)| current == &plot && *size == pixels)
        {
            return;
        }
        let mut output = io::stdout().lock();
        if self.paint(&mut output, &plot, pixels).is_ok() {
            self.active = Some((plot, pixels));
        } else {
            // The full cell chart is already present, including after encoding or transport errors.
            let _ = self.delete(&mut output);
            self.supported = false;
        }
    }

    pub(crate) fn clear(&mut self) {
        let _ = self.delete(&mut io::stdout().lock());
    }

    fn paint(
        &mut self,
        output: &mut impl Write,
        plot: &Plot,
        pixels: CellPixels,
    ) -> io::Result<()> {
        let width = plot.area.width.saturating_mul(pixels.width);
        let height = plot.area.height.saturating_mul(pixels.height);
        if width == 0 || height == 0 || u32::from(width) * u32::from(height) > 1_000_000 {
            return self.delete(output);
        }
        let png = raster::encode(plot, width, height)?;
        let encoded = STANDARD.encode(png);
        self.delete(output)?;
        self.may_have_image = true;
        queue!(output, MoveTo(plot.area.x, plot.area.y))?;
        let chunks = encoded.as_bytes().chunks(4096);
        let count = chunks.len();
        for (index, chunk) in chunks.enumerate() {
            let more = u8::from(index + 1 < count);
            if index == 0 {
                write!(
                    output,
                    "\x1b_Ga=T,f=100,t=d,I={},q=2,C=1,z=1,c={},r={},m={more};",
                    self.number, plot.area.width, plot.area.height,
                )?;
            } else {
                write!(output, "\x1b_Gm={more};")?;
            }
            output.write_all(chunk)?;
            output.write_all(b"\x1b\\")?;
        }
        output.flush()
    }

    fn delete(&mut self, output: &mut impl Write) -> io::Result<()> {
        self.active = None;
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
