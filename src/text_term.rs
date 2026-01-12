use std::io::{Error, Write, stdin, stdout};
use termion::cursor::DetectCursorPos;
use termion::event::Key;
use termion::input::TermRead;
use termion::raw::IntoRawMode;
use termion::terminal_size;

pub struct TextTerm {
    pub offs_x: u32,
    pub offs_y: u32,
    pub view_x: u32,
    pub view_y: u32,
    pub cur_x: u32,
    pub cur_y: u32,
    pub view_cur_x: u32,
    pub view_cur_y: u32,
}

#[derive(PartialEq)]
pub enum CtrlKey {
    None,
    Unknown,
    Left,
    Right,
    Up,
    Down,
    Esc,
    Bsp,
}

pub const MOD_NONE: u32 = 0;
pub const MOD_CTRL: u32 = 0x1;
pub const MOD_ALT: u32 = 0x2;
pub const MOD_META: u32 = 0x4;

pub struct KeyInfo {
    pub text: String,
    pub modifiers: u32,
    pub ctrl_key: CtrlKey,
}

impl TextTerm {
    pub fn get_size(&self) -> (u16, u16) {
        return terminal_size().unwrap();
    }

    pub fn get_abs_cur_pos(&self) -> (u16, u16) {
        let mut stdout = stdout().into_raw_mode().unwrap();
        return stdout.cursor_pos().unwrap();
    }

    pub fn get_key(&self) -> Result<KeyInfo, Error> {
        let stdin = stdin();
        let mut _stdout = stdout().into_raw_mode().unwrap(); // This magically also mods stdin to raw

        for c in stdin.keys() {
            match c {
                Err(e) => return Err(e),
                Ok(c) => match c {
                    Key::Char(c) => {
                        return Ok(KeyInfo {
                            text: c.to_string(),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::None,
                        });
                    }
                    Key::Ctrl(c) => {
                        return Ok(KeyInfo {
                            text: c.to_string(),
                            modifiers: MOD_CTRL,
                            ctrl_key: CtrlKey::None,
                        });
                    }
                    Key::Alt(c) => {
                        return Ok(KeyInfo {
                            text: c.to_string(),
                            modifiers: MOD_ALT,
                            ctrl_key: CtrlKey::None,
                        });
                    }
                    Key::Left => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Left,
                        });
                    }
                    Key::Right => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Right,
                        });
                    }
                    Key::Up => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Up,
                        });
                    }
                    Key::Down => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Down,
                        });
                    }
                    Key::Esc => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Esc,
                        });
                    }
                    Key::Backspace => {
                        return Ok(KeyInfo {
                            text: String::from(""),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Bsp,
                        });
                    }
                    _ => {
                        return Ok(KeyInfo {
                            text: format!("{c:?}"),
                            modifiers: MOD_NONE,
                            ctrl_key: CtrlKey::Unknown,
                        });
                    }
                },
            }
        }
        return Ok(KeyInfo {
            text: String::from(""),
            ctrl_key: CtrlKey::None,
            modifiers: 0,
        });
    }

    pub fn put_text(&self, text: &String) {
        let mut stdout = stdout().into_raw_mode().unwrap();
        let _ = write!(stdout, "{text}");
        stdout.flush().unwrap();
    }
}

pub fn build_text_term() -> TextTerm {
    return TextTerm {
        offs_x: 0,
        offs_y: 0,
        cur_x: 0,
        cur_y: 0,
        view_cur_x: 0,
        view_cur_y: 0,
        view_x: 0,
        view_y: 0,
    };
}
