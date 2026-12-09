use std::{io, time::Duration};

use crossterm::event::{self, Event, KeyEvent, KeyEventKind, MouseEvent};
#[cfg(unix)]
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub(crate) enum Input {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize(u16, u16),
    Exit(u8),
}

pub(crate) struct Events {
    #[cfg(unix)]
    exit_status: Arc<AtomicUsize>,
}

impl Events {
    pub(crate) fn new() -> io::Result<Self> {
        #[cfg(unix)]
        {
            use signal_hook::{consts::signal, flag};

            let exit_status = Arc::new(AtomicUsize::new(0));
            flag::register_usize(signal::SIGINT, Arc::clone(&exit_status), 130)?;
            flag::register_usize(signal::SIGTERM, Arc::clone(&exit_status), 143)?;
            Ok(Self { exit_status })
        }
        #[cfg(not(unix))]
        Ok(Self {})
    }

    pub(crate) fn subscribe(&self) -> io::Result<()> {
        // Crossterm installs its resize listener on the first poll.
        match event::poll(Duration::ZERO) {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn next(&self) -> io::Result<Option<Input>> {
        self.poll(Duration::from_millis(200))
    }

    pub(crate) fn pending(&self) -> io::Result<Option<Input>> {
        self.poll(Duration::ZERO)
    }

    fn poll(&self, timeout: Duration) -> io::Result<Option<Input>> {
        if let Some(status) = self.exit_status() {
            return Ok(Some(Input::Exit(status)));
        }
        match event::poll(timeout) {
            Ok(true) => {}
            Ok(false) => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(None),
            Err(error) => return Err(error),
        }
        match event::read() {
            Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => Ok(Some(Input::Key(key))),
            Ok(Event::Mouse(mouse)) => Ok(Some(Input::Mouse(mouse))),
            Ok(Event::Resize(width, height)) => Ok(Some(Input::Resize(width, height))),
            Ok(_) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn exit_status(&self) -> Option<u8> {
        #[cfg(unix)]
        {
            let status = self.exit_status.load(Ordering::Relaxed);
            u8::try_from(status).ok().filter(|status| *status != 0)
        }
        #[cfg(not(unix))]
        None
    }
}
