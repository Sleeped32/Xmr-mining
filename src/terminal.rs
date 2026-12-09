use std::io::{self, IsTerminal, Stdout, Write};

use crossterm::{
    cursor::{Hide, Show},
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    style::{Attribute, ResetColor, SetAttribute},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

type ShellTerminal = Terminal<CrosstermBackend<Stdout>>;

pub(crate) fn with_terminal<T>(
    run: impl FnOnce(&mut ShellTerminal) -> io::Result<T>,
) -> io::Result<T> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("run inside an interactive terminal"));
    }

    let mut modes = SessionModes::default();
    let result = (|| {
        modes.enter(io::stdout(), enable_raw_mode)?;
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        run(&mut terminal)
    })();

    let restored = modes.restore(io::stdout(), disable_raw_mode);
    // Preserve the original error, while always attempting restoration.
    result.and_then(|value| restored.map(|()| value))
}

#[derive(Default)]
struct SessionModes {
    raw: bool,
    alternate: bool,
}

impl SessionModes {
    fn enter(
        &mut self,
        mut output: impl Write,
        enable_raw: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.raw = true;
        enable_raw()?;
        // A write can fail after putting the terminal in the alternate screen.
        self.alternate = true;
        execute!(output, EnterAlternateScreen, Hide, EnableMouseCapture)
    }

    fn restore(
        &mut self,
        mut output: impl Write,
        disable_raw: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let screen = if self.alternate {
            let mouse = execute!(output, DisableMouseCapture);
            let leave = execute!(output, LeaveAlternateScreen);
            let cursor = execute!(output, Show);
            let style = execute!(output, SetAttribute(Attribute::Reset), ResetColor);
            let result = mouse.and(leave).and(cursor).and(style);
            self.alternate = result.is_err();
            result
        } else {
            Ok(())
        };
        let raw = if self.raw {
            let result = disable_raw();
            self.raw = result.is_err();
            result
        } else {
            Ok(())
        };

        screen.and(raw)
    }
}

impl Drop for SessionModes {
    fn drop(&mut self) {
        let _ = self.restore(io::stdout(), disable_raw_mode);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct FailedFlush(Vec<u8>);

    impl Write for FailedFlush {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("flush interrupted"))
        }
    }

    #[test]
    fn a_partial_screen_enter_can_be_restored() {
        let raw = Cell::new(false);
        let mut modes = SessionModes::default();
        let mut entering = FailedFlush(Vec::new());
        let result = modes.enter(&mut entering, || {
            raw.set(true);
            Ok(())
        });
        assert!(result.is_err());
        assert!(entering.0.starts_with(b"\x1b[?1049h"));

        let mut output = Vec::new();
        modes
            .restore(&mut output, || {
                raw.set(false);
                Ok(())
            })
            .unwrap();
        assert!(
            output.starts_with(b"\x1b[?100"),
            "mouse tracking is disabled first"
        );
        assert!(
            output
                .windows(b"\x1b[?1049l\x1b[?25h".len())
                .any(|window| window == b"\x1b[?1049l\x1b[?25h")
        );
        assert!(!raw.get());
        assert!(!modes.raw && !modes.alternate);
    }

    #[test]
    fn failed_console_output_does_not_prevent_raw_mode_restoration() {
        let raw = Cell::new(false);
        let mut modes = SessionModes {
            raw: true,
            alternate: true,
        };
        assert!(
            modes
                .restore(FailedFlush(Vec::new()), || {
                    raw.set(true);
                    Ok(())
                })
                .is_err()
        );
        assert!(raw.get());
        assert!(!modes.raw && modes.alternate);
        modes.restore(Vec::new(), || unreachable!()).unwrap();
    }
}
