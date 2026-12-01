use std::io::IsTerminal;
use std::sync::OnceLock;

use terminal_colorsaurus::QueryOptions;

pub const SELECTION: Color = Color::Rgb(0x29, 0x3d, 0x50);
pub const SURFACE: Color = Color::Rgb(0x1d, 0x2b, 0x39);

static BACKGROUND: OnceLock<[u8; 3]> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Muted,
    Accent,
    Success,
    Warning,
    Danger,
    Border,
    Selection,
    DiffAdded,
    DiffRemoved,
    DiffContext,
    DiffHeader,
    Background,
}

impl Role {
    pub const fn color(self) -> Color {
        match self {
            Self::Muted | Self::DiffHeader => Color::Rgb(0xb0, 0xbd, 0xcc),
            Self::Accent => Color::Rgb(0x82, 0xd7, 0xe9),
            Self::Success | Self::DiffAdded => Color::Rgb(0x83, 0xdc, 0xa2),
            Self::Warning | Self::Danger => Color::Rgb(0xf4, 0xc6, 0x6a),
            Self::Border => Color::Rgb(0x53, 0x66, 0x7e),
            Self::DiffRemoved => Color::Rgb(0xff, 0x8c, 0x87),
            Self::Plain | Self::Selection | Self::DiffContext | Self::Background => {
                Color::Rgb(0xed, 0xf3, 0xf8)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    Ansi16,
    Ansi256,
    TrueColor,
}

impl ColorDepth {
    pub fn detect() -> Self {
        let colorterm = std::env::var("COLORTERM").unwrap_or_default();
        let term = std::env::var("TERM").unwrap_or_default();
        if colorterm.eq_ignore_ascii_case("truecolor")
            || colorterm.eq_ignore_ascii_case("24bit")
            || term.contains("direct")
            || term.contains("truecolor")
        {
            Self::TrueColor
        } else if term.contains("256color") {
            Self::Ansi256
        } else if term.is_empty() {
            Self::TrueColor
        } else {
            Self::Ansi16
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Ansi(u8),
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn at_depth(self, depth: ColorDepth) -> Self {
        let Self::Rgb(red, green, blue) = self else {
            return self;
        };
        match depth {
            ColorDepth::TrueColor => self,
            ColorDepth::Ansi16 => Self::Ansi(nearest([red, green, blue], 0..16)),
            ColorDepth::Ansi256 => Self::Ansi(nearest([red, green, blue], 16..256)),
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Ansi(index) => indexed(index),
            Self::Rgb(red, green, blue) => [red, green, blue],
        }
    }

    pub fn ratatui(self) -> ratatui::style::Color {
        use ratatui::style::Color as R;
        match self {
            Self::Ansi(index) if index < 16 => [
                R::Black,
                R::Red,
                R::Green,
                R::Yellow,
                R::Blue,
                R::Magenta,
                R::Cyan,
                R::Gray,
                R::DarkGray,
                R::LightRed,
                R::LightGreen,
                R::LightYellow,
                R::LightBlue,
                R::LightMagenta,
                R::LightCyan,
                R::White,
            ][usize::from(index)],
            Self::Ansi(index) => R::Indexed(index),
            Self::Rgb(red, green, blue) => R::Rgb(red, green, blue),
        }
    }
}

pub fn color_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none()
        && std::env::var("CLICOLOR").ok().as_deref() != Some("0")
        && !std::env::var("TERM").is_ok_and(|term| term.eq_ignore_ascii_case("dumb"))
}

// Runs once in raw mode before the input reader starts, so the OSC 11 reply is not lost.
pub fn query_background() {
    BACKGROUND.get_or_init(|| {
        if !std::io::stdout().is_terminal() {
            return [0; 3];
        }
        terminal_colorsaurus::background_color(QueryOptions::default()).map_or([0; 3], |color| {
            let (red, green, blue) = color.scale_to_8bit();
            [red, green, blue]
        })
    });
}

pub fn background() -> [u8; 3] {
    BACKGROUND.get().copied().unwrap_or([0; 3])
}

fn nearest(color: [u8; 3], range: std::ops::Range<u16>) -> u8 {
    range
        .min_by_key(|index| {
            indexed(*index as u8)
                .into_iter()
                .zip(color)
                .map(|(left, right)| (i32::from(left) - i32::from(right)).pow(2))
                .sum::<i32>()
        })
        .unwrap_or(0) as u8
}

fn indexed(index: u8) -> [u8; 3] {
    const ANSI: [[u8; 3]; 16] = [
        [0, 0, 0],
        [128, 0, 0],
        [0, 128, 0],
        [128, 128, 0],
        [0, 0, 128],
        [128, 0, 128],
        [0, 128, 128],
        [192, 192, 192],
        [128, 128, 128],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [0, 0, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
    ];
    if index < 16 {
        ANSI[usize::from(index)]
    } else if index >= 232 {
        [8 + 10 * (index - 232); 3]
    } else {
        let ramp = [0, 95, 135, 175, 215, 255];
        let index = usize::from(index - 16);
        [ramp[index / 36], ramp[index / 6 % 6], ramp[index % 6]]
    }
}
