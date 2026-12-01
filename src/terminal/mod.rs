mod input;
mod sgr;
mod signals;

pub use input::{Input, InputWake, Waited};
pub use sgr::SgrWriter;
pub use signals::{SignalGuard, termination_requested};

pub type Backend<W> = ratatui::backend::CrosstermBackend<SgrWriter<W>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseCapture {
    Enabled,
    Disabled,
}

pub fn reduced_motion() -> bool {
    [
        "DOGIT_REDUCED_MOTION",
        "PREFERS_REDUCED_MOTION",
        "REDUCE_MOTION",
        "REDUCED_MOTION",
    ]
    .into_iter()
    .any(|name| {
        std::env::var(name).is_ok_and(|value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "" | "0" | "false" | "no" | "off"
            )
        })
    })
}
