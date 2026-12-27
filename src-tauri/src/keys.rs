//! Key combinations as text, e.g. "Mod+Shift+K". `Mod` is Ctrl on Windows and Cmd on macOS.
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use tauri_plugin_global_shortcut::{Modifiers, Shortcut};

pub struct Combo {
    modifiers: Vec<Key>,
    key: Key,
}

pub fn parse_combo(text: &str) -> Result<Combo, String> {
    let mut modifiers = Vec::new();
    let mut key = None;
    for token in text.split('+').map(str::trim) {
        let modifier = match token.to_ascii_lowercase().as_str() {
            "" => return Err(if text.is_empty() { "choose a shortcut.".into() } else { format!("\"{text}\" isn't a complete shortcut.") }),
            "mod" if cfg!(target_os = "macos") => Key::Meta,
            "mod" | "ctrl" => Key::Control,
            "alt" => Key::Alt,
            "shift" => Key::Shift,
            "win" | "cmd" => Key::Meta,
            _ => {
                if key.replace(parse_key(token)?).is_some() {
                    return Err(format!("\"{text}\" has more than one main key."));
                }
                continue;
            }
        };
        if !modifiers.contains(&modifier) {
            modifiers.push(modifier);
        }
    }
    let key = key.ok_or_else(|| format!("\"{text}\" needs a main key."))?;
    Ok(Combo { modifiers, key })
}

fn parse_key(token: &str) -> Result<Key, String> {
    let mut chars = token.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        // On Windows letters and digits map straight to virtual keys, which shortcuts need.
        #[cfg(windows)]
        if c.is_ascii_alphanumeric() {
            return Ok(Key::Other(c.to_ascii_uppercase() as u32));
        }
        return Ok(Key::Unicode(c.to_ascii_lowercase()));
    }
    Ok(match token.to_ascii_lowercase().as_str() {
        "plus" => Key::Unicode('+'),
        "minus" => Key::Unicode('-'),
        "equal" => Key::Unicode('='),
        "comma" => Key::Unicode(','),
        "period" => Key::Unicode('.'),
        "slash" => Key::Unicode('/'),
        "backslash" => Key::Unicode('\\'),
        "semicolon" => Key::Unicode(';'),
        "quote" => Key::Unicode('\''),
        "backquote" => Key::Unicode('`'),
        "bracketleft" => Key::Unicode('['),
        "bracketright" => Key::Unicode(']'),
        "space" => Key::Space,
        "enter" => Key::Return,
        "tab" => Key::Tab,
        "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "f13" => Key::F13,
        "f14" => Key::F14,
        "f15" => Key::F15,
        "f16" => Key::F16,
        "f17" => Key::F17,
        "f18" => Key::F18,
        "f19" => Key::F19,
        "f20" => Key::F20,
        _ => return Err(format!("\"{token}\" isn't a key this app can press.")),
    })
}

/// Parses the key that opens the ring, refusing ones that would break normal typing.
pub fn parse_trigger(text: &str) -> Result<Shortcut, String> {
    let bad = || format!("\"{text}\" can't be used to open the ring.");
    let translated: Vec<&str> = text
        .split('+')
        .map(|t| match t.trim().to_ascii_lowercase().as_str() {
            "mod" => "CmdOrCtrl",
            "win" | "cmd" => "Super",
            _ => t.trim(),
        })
        .collect();
    let shortcut: Shortcut = translated.join("+").parse().map_err(|_| bad())?;
    let name = shortcut.key.to_string();
    let is_function_key = name.starts_with('F') && name[1..].parse::<u8>().is_ok();
    let is_spare = is_function_key || name.starts_with("Media") || name.starts_with("Audio")
        || ["Pause", "ScrollLock", "PrintScreen", "Insert"].contains(&name.as_str());
    let strong = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
    if !is_spare && !shortcut.mods.intersects(strong) {
        return Err(format!("\"{text}\" is needed for typing. Add Ctrl, Alt or Cmd, or use a function key."));
    }
    Ok(shortcut)
}

/// The error when macOS hasn't been told to let this app press keys.
pub const NOT_ALLOWED: &str = "Open Ring isn't allowed to press keys yet.";

fn keyboard() -> Result<Enigo, String> {
    // The settings window explains the permission, so enigo mustn't ask for it as well.
    if !crate::platform::can_press_keys() {
        return Err(NOT_ALLOWED.into());
    }
    Enigo::new(&Settings::default()).map_err(|e| e.to_string())
}

/// Must run on the main thread: macOS looks up the keyboard layout there.
pub fn tap(key: Key) -> Result<(), String> {
    keyboard()?.key(key, Direction::Click).map_err(|e| e.to_string())
}

/// Must run on the main thread, like [`tap`].
pub fn type_text(text: &str) -> Result<(), String> {
    keyboard()?.text(text).map_err(|e| e.to_string())
}

/// On macOS enigo picks the number pad's key for digits and symbols such as "/", which most
/// shortcuts ignore, so this finds the ordinary key instead.
fn main_row(key: Key) -> Key {
    #[cfg(target_os = "macos")]
    if let Key::Unicode(c) = key {
        // The digit row has the same codes on every layout, even where digits need Shift.
        const DIGITS: [u32; 10] = [29, 18, 19, 20, 21, 23, 22, 26, 28, 25];
        let code = c.to_digit(10).map(|d| DIGITS[d as usize]).or_else(|| crate::platform::key_code(c));
        return code.map_or(key, Key::Other);
    }
    key
}

/// Must run on the main thread, like [`tap`].
pub fn send(combo: &Combo) -> Result<(), String> {
    let mut kb = keyboard()?;
    let mut result = Ok(());
    let mut pressed = Vec::new();
    for &m in &combo.modifiers {
        result = kb.key(m, Direction::Press);
        if result.is_err() {
            break;
        }
        pressed.push(m);
    }
    if result.is_ok() {
        result = kb.key(main_row(combo.key), Direction::Click);
    }
    for m in pressed.into_iter().rev() {
        let released = kb.key(m, Direction::Release);
        result = result.and(released);
    }
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combos() {
        let c = parse_combo("Mod+Shift+Plus").unwrap();
        assert_eq!(c.modifiers.len(), 2);
        assert_eq!(c.key, Key::Unicode('+'));
        for bad in ["", "Mod+", "Mod", "A+B", "Banana"] {
            assert!(parse_combo(bad).is_err(), "{bad}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn digits_use_the_main_row() {
        assert_eq!(main_row(Key::Unicode('5')), Key::Other(23));
        assert_eq!(main_row(Key::Unicode('0')), Key::Other(29));
        assert_eq!(main_row(Key::Space), Key::Space);
    }

    #[test]
    fn triggers_must_not_block_typing() {
        for ok in ["F8", "Shift+F8", "Mod+Space", "Alt+Q", "Win+Up", "F24"] {
            assert!(parse_trigger(ok).is_ok(), "{ok}");
        }
        for bad in ["A", "Shift+A", "Space", "Enter", "", "Mod", "Banana"] {
            assert!(parse_trigger(bad).is_err(), "{bad}");
        }
    }
}
