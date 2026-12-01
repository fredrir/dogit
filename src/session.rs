use std::io::{self, Stdout, Write};

use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;

use crate::terminal::{Backend, MouseCapture, SgrWriter};

pub struct Session {
    terminal: Terminal<Backend<Stdout>>,
    keyboard_flags: Option<KeyboardEnhancementFlags>,
    mouse_capture: MouseCapture,
    editor_selection: bool,
}

impl Session {
    pub fn new(mouse: MouseCapture) -> io::Result<Self> {
        enable_raw_mode()?;
        crate::theme::query_background();
        let terminal = match enter(mouse) {
            Ok(terminal) => terminal,
            Err(error) => {
                let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
                let _ = disable_raw_mode();
                return Err(error);
            }
        };
        let mut session = Self {
            terminal,
            keyboard_flags: None,
            mouse_capture: mouse,
            editor_selection: false,
        };
        session.terminal.hide_cursor()?;
        if mouse == MouseCapture::Disabled {
            execute!(io::stdout(), DisableMouseCapture)?;
        }
        execute!(io::stdout(), EnableBracketedPaste, EnableFocusChange)?;
        session.set_tree_shortcuts(false)?;
        Ok(session)
    }

    pub fn set_tree_shortcuts(&mut self, enabled: bool) -> io::Result<()> {
        let mut flags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
        if enabled {
            flags |= KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
                | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
                | KeyboardEnhancementFlags::REPORT_EVENT_TYPES;
        }
        if self.keyboard_flags == Some(flags) {
            return Ok(());
        }
        if self.keyboard_flags.is_some() {
            execute!(io::stdout(), PopKeyboardEnhancementFlags)?;
            self.keyboard_flags = None;
        }
        execute!(io::stdout(), PushKeyboardEnhancementFlags(flags))?;
        self.keyboard_flags = Some(flags);
        Ok(())
    }

    pub fn terminal(&mut self) -> &mut Terminal<Backend<Stdout>> {
        &mut self.terminal
    }

    pub fn set_mouse_capture(&mut self, mouse: MouseCapture) -> io::Result<()> {
        if self.mouse_capture != mouse {
            match mouse {
                MouseCapture::Enabled => execute!(io::stdout(), EnableMouseCapture)?,
                MouseCapture::Disabled => execute!(io::stdout(), DisableMouseCapture)?,
            }
            self.mouse_capture = mouse;
        }
        Ok(())
    }

    pub fn set_editor_selection(&mut self, selected: bool) -> io::Result<()> {
        if self.editor_selection != selected {
            let value = if selected { "MQ==" } else { "MA==" };
            let mut output = io::stdout().lock();
            write!(output, "\x1b]1337;SetUserVar=APP_SELECTION={value}\x07")?;
            output.flush()?;
            self.editor_selection = selected;
        }
        Ok(())
    }
}

fn enter(mouse: MouseCapture) -> io::Result<Terminal<Backend<Stdout>>> {
    let mut stdout = io::stdout();
    match mouse {
        MouseCapture::Enabled => execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?,
        MouseCapture::Disabled => execute!(stdout, EnterAlternateScreen)?,
    }
    Terminal::new(Backend::new(SgrWriter::new(stdout)))
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.set_editor_selection(false);
        if self.keyboard_flags.is_some() {
            let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
        }
        let _ = execute!(io::stdout(), DisableBracketedPaste, DisableFocusChange);
        let _ = self.terminal.show_cursor();
        if self.mouse_capture == MouseCapture::Enabled {
            let _ = execute!(self.terminal.backend_mut(), DisableMouseCapture);
        }
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}
