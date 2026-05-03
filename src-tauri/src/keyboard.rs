//! Input simulation (keyboard + mouse).
//!
//! Enigo's X11 backend holds a `Display*` and is `!Send`, so a single
//! [`Enigo`] is owned by a dedicated OS thread. The rest of the app talks
//! to it through an unbounded `mpsc` channel via [`KeyboardHandle`].
//!
//! Profile tokens received over the channel are dispatched in [`click`]:
//! mouse tokens (`scroll_up`, `mouse_left`, …) are routed through enigo's
//! `Mouse` trait via [`crate::mouse`]; everything else is treated as a key.
//!
//! On Linux/macOS we drive keyboard input via virtual keys (`Enigo::key`).
//!
//! On Windows we bypass enigo for keyboard and call `SendInput` directly with
//! DirectInput Set 1 scancodes, because Rouvy use raw input and
//! ignore VK-level events. Bypassing enigo is required for extended keys
//! (arrows, numpad): enigo 0.3 sets `KEYEVENTF_EXTENDEDKEY` correctly but
//! still passes `0xE0XX` to `wScan`, whereas the Win32 contract wants the
//! prefix stripped (`wScan = 0xXX`) when the extended flag is set. Mouse
//! events on Windows go through enigo unchanged — no equivalent quirk.

use std::sync::mpsc::{Sender, channel};
use std::thread;

#[cfg(not(target_os = "windows"))]
use enigo::{Direction, Keyboard};
use enigo::{Enigo, Key, Settings};
use tracing::{error, warn};

/// Resolves a profile key name (`"up"`, `"return"`, `"a"`, `"5"`, …) to an
/// `enigo::Key`. Used on platforms where we drive enigo via virtual keys.
pub fn parse_key(name: &str) -> Option<Key> {
    Some(match name.to_ascii_lowercase().as_str() {
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "return" => Key::Return,
        "escape" => Key::Escape,
        "space" => Key::Space,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        s => {
            let mut chars = s.chars();
            let c = chars.next()?;
            if chars.next().is_some() || !c.is_ascii_alphanumeric() {
                return None;
            }
            Key::Unicode(c)
        }
    })
}

/// Resolves a profile key name to a Set 1 hardware scancode (used on
/// Windows, where Rouvy only see raw scancode input).
///
/// Extended keys (arrows, numpad navigation, …) carry no `0xE0` prefix or
/// `0x80` bit in the returned value: they're plain scancodes. `send_scancode`
/// recognizes them via [`is_extended`] and pairs them with
/// `KEYEVENTF_EXTENDEDKEY`. This matches `MapVirtualKey(vk, MAPVK_VK_TO_VSC)`
/// output and what pydirectinput actually sends.
pub fn parse_scancode(name: &str) -> Option<u16> {
    Some(match name.to_ascii_lowercase().as_str() {
        "up" => 0x48,
        "down" => 0x50,
        "left" => 0x4B,
        "right" => 0x4D,
        "escape" => 0x01,
        "return" => 0x1C,
        "space" => 0x39,
        "tab" => 0x0F,
        "backspace" => 0x0E,
        "1" => 0x02,
        "2" => 0x03,
        "3" => 0x04,
        "4" => 0x05,
        "5" => 0x06,
        "6" => 0x07,
        "7" => 0x08,
        "8" => 0x09,
        "9" => 0x0A,
        "0" => 0x0B,
        "q" => 0x10,
        "w" => 0x11,
        "e" => 0x12,
        "r" => 0x13,
        "t" => 0x14,
        "y" => 0x15,
        "u" => 0x16,
        "i" => 0x17,
        "o" => 0x18,
        "p" => 0x19,
        "a" => 0x1E,
        "s" => 0x1F,
        "d" => 0x20,
        "f" => 0x21,
        "g" => 0x22,
        "h" => 0x23,
        "j" => 0x24,
        "k" => 0x25,
        "l" => 0x26,
        "z" => 0x2C,
        "x" => 0x2D,
        "c" => 0x2E,
        "v" => 0x2F,
        "b" => 0x30,
        "n" => 0x31,
        "m" => 0x32,
        _ => return None,
    })
}

#[derive(Clone)]
pub struct KeyboardHandle {
    tx: Sender<String>,
}

impl KeyboardHandle {
    pub fn spawn() -> Self {
        let (tx, rx) = channel::<String>();
        thread::Builder::new()
            .name("squarectl-enigo".into())
            .spawn(move || {
                let mut enigo = match Enigo::new(&Settings::default()) {
                    Ok(e) => e,
                    Err(e) => {
                        error!("failed to initialize enigo: {e}");
                        return;
                    }
                };
                while let Ok(name) = rx.recv() {
                    click(&mut enigo, &name);
                }
            })
            .expect("failed to spawn enigo thread");
        Self { tx }
    }

    pub fn click(&self, key_name: String) {
        let _ = self.tx.send(key_name);
    }
}

#[cfg(not(target_os = "windows"))]
fn click(enigo: &mut Enigo, name: &str) {
    if let Some((length, axis)) = crate::mouse::parse_scroll(name) {
        crate::mouse::scroll(enigo, length, axis);
        return;
    }
    let Some(key) = parse_key(name) else {
        warn!("unknown action '{name}'");
        return;
    };
    if let Err(e) = enigo.key(key, Direction::Click) {
        error!("enigo key '{name}': {e}");
    }
}

#[cfg(target_os = "windows")]
fn click(enigo: &mut Enigo, name: &str) {
    if let Some((length, axis)) = crate::mouse::parse_scroll(name) {
        crate::mouse::scroll(enigo, length, axis);
        return;
    }
    let Some(scancode) = parse_scancode(name) else {
        warn!("unknown action '{name}'");
        return;
    };
    if let Err(e) = send_scancode(scancode) {
        error!("SendInput '{name}' (0x{scancode:04X}): {e}");
    }
}

/// Scancodes that need `KEYEVENTF_EXTENDEDKEY` (arrows — i.e. the keys whose
/// PS/2 sequence is `0xE0`-prefixed on real hardware).
#[cfg(any(target_os = "windows", test))]
fn is_extended(scancode: u16) -> bool {
    matches!(scancode, 0x48 | 0x50 | 0x4B | 0x4D)
}

#[cfg(target_os = "windows")]
fn numlock_on() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_NUMLOCK};
    // Toggle state lives in the low bit; the high bit reports whether the
    // key is currently held.
    unsafe { GetKeyState(VK_NUMLOCK.0 as i32) & 0x01 != 0 }
}

#[cfg(target_os = "windows")]
fn send_scancode(scancode: u16) -> std::io::Result<()> {
    use std::mem::size_of;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, SendInput, VIRTUAL_KEY,
    };

    fn send_one(scan: u16, flags: KEYBD_EVENT_FLAGS) -> std::io::Result<()> {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
        if sent != 1 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    let extended = is_extended(scancode);
    let mut down_flags = KEYEVENTF_SCANCODE;
    if extended {
        down_flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let up_flags = down_flags | KEYEVENTF_KEYUP;

    // NumLock workaround: when NumLock is on, `SendInput` with a bare arrow
    // scancode (0x48 / 0x50 / 0x4B / 0x4D) is reinterpreted by Windows as a
    // numpad digit even with `KEYEVENTF_EXTENDEDKEY` set, so apps that read
    // raw scancodes (Rouvy, …) see the wrong key. Bracketing the event
    // with a synthetic `0xE0` prefix scancode on each side forces the
    // raw input stream to carry the extended marker. Mirrors pydirectinput.
    let needs_e0_prefix = extended && numlock_on();

    if needs_e0_prefix {
        send_one(0xE0, KEYEVENTF_SCANCODE)?;
    }
    send_one(scancode, down_flags)?;
    // Hold for one frame's worth so apps that poll keyboard state per
    // render frame (Rouvy's steering input, ~60fps → 16ms) reliably see
    // the press. Pydirectinput is naturally this slow due to Python
    // overhead; in Rust we have to wait explicitly.
    std::thread::sleep(std::time::Duration::from_millis(30));
    send_one(scancode, up_flags)?;
    if needs_e0_prefix {
        send_one(0xE0, KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_key_handles_named_and_character_keys() {
        assert!(matches!(parse_key("up"), Some(Key::UpArrow)));
        assert!(matches!(parse_key("RETURN"), Some(Key::Return)));
        assert!(matches!(parse_key("space"), Some(Key::Space)));
        assert!(matches!(parse_key("a"), Some(Key::Unicode('a'))));
        assert!(matches!(parse_key("5"), Some(Key::Unicode('5'))));
    }

    #[test]
    fn parse_key_rejects_unknown_names() {
        assert!(parse_key("").is_none());
        assert!(parse_key("foo").is_none());
        assert!(parse_key("!").is_none());
        assert!(parse_key("ab").is_none());
    }

    #[test]
    fn parse_scancode_arrow_keys_are_marked_extended() {
        assert_eq!(parse_scancode("up"), Some(0x48));
        assert_eq!(parse_scancode("down"), Some(0x50));
        assert_eq!(parse_scancode("left"), Some(0x4B));
        assert_eq!(parse_scancode("right"), Some(0x4D));
        for sc in [0x48, 0x50, 0x4B, 0x4D] {
            assert!(is_extended(sc), "0x{sc:02X} should be extended");
        }
        for sc in [0x01, 0x1C, 0x1E, 0x39] {
            assert!(!is_extended(sc), "0x{sc:02X} should not be extended");
        }
    }

    #[test]
    fn parse_scancode_named_keys() {
        assert_eq!(parse_scancode("escape"), Some(0x01));
        assert_eq!(parse_scancode("return"), Some(0x1C));
        assert_eq!(parse_scancode("space"), Some(0x39));
        assert_eq!(parse_scancode("tab"), Some(0x0F));
        assert_eq!(parse_scancode("backspace"), Some(0x0E));
    }

    #[test]
    fn parse_scancode_letters_and_digits() {
        assert_eq!(parse_scancode("a"), Some(0x1E));
        assert_eq!(parse_scancode("z"), Some(0x2C));
        assert_eq!(parse_scancode("q"), Some(0x10));
        assert_eq!(parse_scancode("p"), Some(0x19));
        assert_eq!(parse_scancode("1"), Some(0x02));
        assert_eq!(parse_scancode("0"), Some(0x0B));
    }

    #[test]
    fn parse_scancode_is_case_insensitive() {
        assert_eq!(parse_scancode("UP"), Some(0x48));
        assert_eq!(parse_scancode("Return"), Some(0x1C));
        assert_eq!(parse_scancode("A"), Some(0x1E));
    }

    #[test]
    fn parse_scancode_rejects_unknown() {
        assert!(parse_scancode("").is_none());
        assert!(parse_scancode("foo").is_none());
        assert!(parse_scancode("!").is_none());
        assert!(parse_scancode("ab").is_none());
    }

    #[test]
    fn key_and_scancode_tables_cover_the_same_vocabulary() {
        let names = [
            "up",
            "down",
            "left",
            "right",
            "return",
            "escape",
            "space",
            "tab",
            "backspace",
            "a",
            "b",
            "c",
            "d",
            "e",
            "f",
            "g",
            "h",
            "i",
            "j",
            "k",
            "l",
            "m",
            "n",
            "o",
            "p",
            "q",
            "r",
            "s",
            "t",
            "u",
            "v",
            "w",
            "x",
            "y",
            "z",
            "0",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
        ];
        for n in names {
            assert!(parse_key(n).is_some(), "parse_key missing '{n}'");
            assert!(parse_scancode(n).is_some(), "parse_scancode missing '{n}'");
        }
    }
}
