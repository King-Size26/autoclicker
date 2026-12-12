use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use eframe::egui;

#[derive(Clone, Copy)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub code: Code,
}

impl HotkeySpec {
    pub fn new(ctrl: bool, alt: bool, shift: bool, code: Code) -> Self {
        Self { ctrl, alt, shift, code }
    }

    pub fn modifiers(&self) -> Option<Modifiers> {
        let mut m = Modifiers::empty();
        if self.ctrl { m |= Modifiers::CONTROL; }
        if self.alt { m |= Modifiers::ALT; }
        if self.shift { m |= Modifiers::SHIFT; }
        if m.is_empty() { None } else { Some(m) }
    }

    pub fn hotkey(&self) -> HotKey {
        HotKey::new(self.modifiers(), self.code)
    }

    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl { parts.push("Ctrl"); }
        if self.alt { parts.push("Alt"); }
        if self.shift { parts.push("Shift"); }
        let key = format!("{:?}", self.code);
        let key = if key.starts_with("Key") { &key[3..] } else { &key };
        let key = if key.starts_with("Digit") { &key[5..] } else { key };
        parts.push(key);
        parts.join(" + ")
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut code_str = String::new();

        for part in s.split('+') {
            let p = part.trim().to_lowercase();
            match p.as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                _ => code_str = part.trim().to_string(),
            }
        }

        let code: Code = code_str.parse().ok()?;
        Some(Self::new(ctrl, alt, shift, code))
    }

    pub fn to_str(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl { parts.push("ctrl"); }
        if self.alt { parts.push("alt"); }
        if self.shift { parts.push("shift"); }
        let code = format!("{:?}", self.code).to_lowercase();
        parts.push(&code);
        parts.join("+")
    }
}

pub fn code_from_egui(key: egui::Key) -> Option<Code> {
    use egui::Key as K;
    Some(match key {
        K::ArrowUp => Code::ArrowUp,
        K::ArrowDown => Code::ArrowDown,
        K::ArrowLeft => Code::ArrowLeft,
        K::ArrowRight => Code::ArrowRight,
        K::Escape => Code::Escape,
        K::Tab => Code::Tab,
        K::Backspace => Code::Backspace,
        K::Enter => Code::Enter,
        K::Space => Code::Space,
        K::Delete => Code::Delete,
        K::Home => Code::Home,
        K::End => Code::End,
        K::PageUp => Code::PageUp,
        K::PageDown => Code::PageDown,
        K::Minus => Code::Minus,
        K::Period => Code::Period,
        K::Comma => Code::Comma,
        K::Semicolon => Code::Semicolon,
        K::Quote => Code::Quote,
        K::Slash => Code::Slash,
        K::Backslash => Code::Backslash,
        K::OpenBracket => Code::BracketLeft,
        K::CloseBracket => Code::BracketRight,
        K::Backtick => Code::Backquote,
        K::Equals => Code::Equal,
        K::Plus => Code::Equal,
        K::Num0 => Code::Digit0,
        K::Num1 => Code::Digit1,
        K::Num2 => Code::Digit2,
        K::Num3 => Code::Digit3,
        K::Num4 => Code::Digit4,
        K::Num5 => Code::Digit5,
        K::Num6 => Code::Digit6,
        K::Num7 => Code::Digit7,
        K::Num8 => Code::Digit8,
        K::Num9 => Code::Digit9,
        K::A => Code::KeyA,
        K::B => Code::KeyB,
        K::C => Code::KeyC,
        K::D => Code::KeyD,
        K::E => Code::KeyE,
        K::F => Code::KeyF,
        K::G => Code::KeyG,
        K::H => Code::KeyH,
        K::I => Code::KeyI,
        K::J => Code::KeyJ,
        K::K => Code::KeyK,
        K::L => Code::KeyL,
        K::M => Code::KeyM,
        K::N => Code::KeyN,
        K::O => Code::KeyO,
        K::P => Code::KeyP,
        K::Q => Code::KeyQ,
        K::R => Code::KeyR,
        K::S => Code::KeyS,
        K::T => Code::KeyT,
        K::U => Code::KeyU,
        K::V => Code::KeyV,
        K::W => Code::KeyW,
        K::X => Code::KeyX,
        K::Y => Code::KeyY,
        K::Z => Code::KeyZ,
        K::F1 => Code::F1,
        K::F2 => Code::F2,
        K::F3 => Code::F3,
        K::F4 => Code::F4,
        K::F5 => Code::F5,
        K::F6 => Code::F6,
        K::F7 => Code::F7,
        K::F8 => Code::F8,
        K::F9 => Code::F9,
        K::F10 => Code::F10,
        K::F11 => Code::F11,
        K::F12 => Code::F12,
        _ => return None,
    })
}
