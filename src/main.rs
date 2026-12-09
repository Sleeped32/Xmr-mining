mod app;
mod data;
mod event;
mod graphics;
mod terminal;
mod ui;

use std::{io, process::ExitCode};

use app::{App, Response};
use event::{Events, Input};
use ratatui::layout::{Position, Rect};
use ui::layout::Profile;

fn copy_to_clipboard(text: &str) -> io::Result<()> {
    use base64::Engine as _;
    use std::io::Write as _;

    let payload = base64::engine::general_purpose::STANDARD.encode(text);
    let mut stdout = io::stdout();
    write!(stdout, "\x1b]52;c;{payload}\x1b\\")?;
    stdout.flush()
}

/// Applies a key or mouse response. Returns `false` when the app should quit.
fn apply_response(app: &mut App, response: Response, redraw: &mut bool) -> io::Result<bool> {
    match response {
        Response::Quit => return Ok(false),
        Response::Redraw => *redraw = true,
        Response::Unchanged => {}
        Response::Copy(text) => copy_to_clipboard(&text)?,
        Response::Export(format) => {
            let dir = data::export::default_dir();
            let note = match data::export::write(&app.data, app.mode, app.range(), format, &dir) {
                Ok(path) => format!("exported {}", path.display()),
                Err(error) => format!("export failed: {error}"),
            };
            app.set_status_note(note);
            *redraw = true;
        }
    }
    Ok(true)
}

fn main() -> ExitCode {
    match run() {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("hashvault-tui: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<u8> {
    let config = data::LiveConfig::from_env()?;
    let events = Events::new()?;
    terminal::with_terminal(|terminal| {
        let (mut graphics, mut startup_keys) = graphics::Graphics::start();
        events.subscribe()?;
        let mut app = App::new(data::DashboardData::load(config)?);
        app.tick();
        let mut profile = Profile::BelowMinimum;
        let mut last_title = String::new();
        loop {
            let size = terminal.size()?;
            if size == terminal.get_frame().area().as_size() {
                graphics.restore_headline()?;
            } else {
                // Clear the old glyph footprint even if a second resize returns to the old size.
                graphics.discard_headline();
                graphics.clear();
                terminal.resize(Rect::from((Position::ORIGIN, size)))?;
            }
            let mut presentation = ui::Presentation::default();
            app.prepare_worker_chart();
            let completed = terminal.draw(|frame| {
                profile = Profile::from_size(frame.area().width, frame.area().height);
                presentation = ui::render(frame, &app, profile, graphics.cell_style);
            })?;
            if completed.area.as_size() != size {
                graphics.clear();
            }
            graphics.show_headline(presentation.headline)?;
            graphics.sync(presentation.plot);
            let title = ui::terminal_title(&app);
            if title != last_title {
                crossterm::execute!(io::stdout(), crossterm::terminal::SetTitle(title.clone()))?;
                last_title = title;
            }

            let mut redraw = false;
            while !redraw {
                // Consume a bounded burst before drawing so resizes render the newest size.
                for index in 0..16 {
                    let input = if let Some(key) = startup_keys.pop_front() {
                        Some(Input::Key(key))
                    } else if index == 0 {
                        events.next()?
                    } else {
                        events.pending()?
                    };
                    let Some(event) = input else { break };
                    match event {
                        Input::Key(key) => {
                            let response = app.handle_key(key, profile);
                            if !apply_response(&mut app, response, &mut redraw)? {
                                return Ok(0);
                            }
                        }
                        Input::Mouse(mouse) => {
                            let response = app.handle_mouse(mouse, &presentation.hits, profile);
                            if !apply_response(&mut app, response, &mut redraw)? {
                                return Ok(0);
                            }
                        }
                        Input::Resize(width, height) => {
                            graphics.clear();
                            profile = Profile::from_size(width, height);
                            redraw = true;
                        }
                        Input::Exit(status) => return Ok(status),
                    }
                }
                redraw |= app.tick();
            }
        }
    })
}
