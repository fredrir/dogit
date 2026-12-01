use std::cell::Cell;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, ioctl_fionread};
use rustix::termios::tcgetwinsize;
use signal_hook::SigId;

use super::signals::TERMINATION;

const LOST: PollFlags = PollFlags::HUP.union(PollFlags::ERR).union(PollFlags::NVAL);

#[derive(Debug)]
pub enum Waited {
    Event(Event),
    Idle,
    HangUp,
}

#[derive(Clone)]
pub struct InputWake(Arc<UnixStream>);

impl InputWake {
    pub fn wake(&self) {
        let _ = (&*self.0).write(&[1]);
    }
}

pub struct Input {
    stdin: io::Stdin,
    wake_reader: UnixStream,
    waker: InputWake,
    signal_wakes: Vec<SigId>,
    queued: Cell<bool>,
    measured: Cell<Option<(u16, u16)>>,
}

impl Input {
    pub fn new() -> io::Result<Self> {
        let (wake_reader, wake_writer) = UnixStream::pair()?;
        wake_reader.set_nonblocking(true)?;
        wake_writer.set_nonblocking(true)?;
        let mut input = Self {
            stdin: io::stdin(),
            wake_reader,
            waker: InputWake(Arc::new(wake_writer)),
            signal_wakes: Vec::with_capacity(TERMINATION.len()),
            queued: Cell::new(false),
            measured: Cell::new(None),
        };
        for signal in TERMINATION {
            let writer = input.waker.0.try_clone()?;
            input
                .signal_wakes
                .push(signal_hook::low_level::pipe::register(signal, writer)?);
        }
        input.measured.set(input.size());
        if !input.hung_up()? {
            let _ = event::poll(Duration::ZERO)?;
        }
        Ok(input)
    }

    pub fn waker(&self) -> InputWake {
        self.waker.clone()
    }

    fn revents(&self, timeout: Duration, wake: bool) -> io::Result<PollFlags> {
        let timeout = Timespec::try_from(timeout).ok();
        let mut watched = [
            PollFd::new(&self.stdin, PollFlags::IN),
            PollFd::new(&self.wake_reader, PollFlags::IN),
        ];
        let count = if wake { 2 } else { 1 };
        match poll(&mut watched[..count], timeout.as_ref()) {
            Ok(0) | Err(Errno::INTR) => return Ok(PollFlags::empty()),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        if wake && watched[1].revents().contains(PollFlags::IN) {
            let mut bytes = [0; 256];
            while (&self.wake_reader)
                .read(&mut bytes)
                .is_ok_and(|size| size > 0)
            {}
        }
        Ok(watched[0].revents())
    }

    fn size(&self) -> Option<(u16, u16)> {
        let size = tcgetwinsize(&self.stdin).ok()?;
        (size.ws_col > 0 && size.ws_row > 0).then_some((size.ws_col, size.ws_row))
    }

    fn resized(&self) -> Option<Event> {
        let size = self.size()?;
        if self.measured.get() == Some(size) {
            return None;
        }
        self.measured.set(Some(size));
        Some(Event::Resize(size.0, size.1))
    }

    fn hung_up(&self) -> io::Result<bool> {
        let flags = self.revents(Duration::ZERO, false)?;
        if flags.intersects(LOST) {
            return Ok(true);
        }
        Ok(flags.contains(PollFlags::IN) && ioctl_fionread(&self.stdin)? == 0)
    }

    pub fn wait(&self, timeout: Duration) -> io::Result<Waited> {
        let deadline = Instant::now() + timeout;
        loop {
            if self.queued.get() {
                if self.hung_up()? {
                    return Ok(Waited::HangUp);
                }
                if event::poll(Duration::ZERO)? {
                    return Ok(Waited::Event(event::read()?));
                }
                self.queued.set(false);
            }

            if let Some(resize) = self.resized() {
                return Ok(Waited::Event(resize));
            }

            let left = deadline.saturating_duration_since(Instant::now());
            let ready = self.revents(left, true)?;
            if ready.intersects(LOST) {
                return Ok(Waited::HangUp);
            }
            if !ready.contains(PollFlags::IN) {
                if let Some(resize) = self.resized() {
                    return Ok(Waited::Event(resize));
                }
                return Ok(Waited::Idle);
            }
            if ioctl_fionread(&self.stdin)? == 0 {
                return Ok(Waited::HangUp);
            }

            if event::poll(Duration::ZERO)? {
                self.queued.set(true);
                return Ok(Waited::Event(event::read()?));
            }
            if deadline.saturating_duration_since(Instant::now()).is_zero() {
                return Ok(Waited::Idle);
            }
        }
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        for wake in self.signal_wakes.drain(..) {
            signal_hook::low_level::unregister(wake);
        }
    }
}
