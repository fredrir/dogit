use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

use signal_hook::SigId;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::low_level::{emulate_default_handler, unregister};

pub(super) const TERMINATION: [i32; 3] = [SIGINT, SIGTERM, SIGHUP];

static RECEIVED: AtomicUsize = AtomicUsize::new(0);

pub struct SignalGuard {
    actions: Vec<SigId>,
    reraise: bool,
}

impl SignalGuard {
    pub fn new() -> io::Result<Self> {
        Self::install(true)
    }

    // Records signals without dying, while a foreground child owns the terminal.
    pub fn handoff() -> io::Result<Self> {
        Self::install(false)
    }

    fn install(reraise: bool) -> io::Result<Self> {
        RECEIVED.store(0, Ordering::Release);
        let mut guard = Self {
            actions: Vec::with_capacity(TERMINATION.len()),
            reraise,
        };
        for signal in TERMINATION {
            guard.actions.push(signal_hook::flag::register_usize(
                signal,
                &RECEIVED,
                signal as usize,
            )?);
        }
        Ok(guard)
    }
}

impl Drop for SignalGuard {
    fn drop(&mut self) {
        for action in self.actions.drain(..) {
            unregister(action);
        }
        let signal = RECEIVED.load(Ordering::Acquire);
        if self.reraise && signal != 0 {
            let _ = emulate_default_handler(signal as i32);
        }
    }
}

pub fn termination_requested() -> bool {
    RECEIVED.load(Ordering::Acquire) != 0
}
