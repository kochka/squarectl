//! Mouse simulation via enigo.
//!
//! Mouse actions live in profiles as plain string tokens (`"scroll_up"`, …)
//! so they share the same `Action::Single`/`Toggle` plumbing as keystrokes.
//! Dispatch happens in [`crate::keyboard::click`]: it tries [`parse_scroll`]
//! first and falls back to keyboard parsing.
//!
//! Only wheel scrolling is exposed: mouse clicks without cursor positioning
//! aren't useful, and cursor movement is out of scope.

use enigo::{Axis, Enigo, Mouse};
use tracing::error;

/// Lines per scroll token. Enigo's `length` is in lines and most apps treat
/// 3 lines ≈ one physical wheel notch on Windows, so a single press feels
/// like a real wheel click instead of a tiny nudge.
const SCROLL_STEP: i32 = 3;

/// Resolves a profile token to a `(length, axis)` scroll. Returns `None` for
/// tokens that aren't mouse-related — the caller should then try keyboard
/// parsing. `length` follows enigo's convention: positive scrolls down/right,
/// negative scrolls up/left.
pub fn parse_scroll(name: &str) -> Option<(i32, Axis)> {
    Some(match name.to_ascii_lowercase().as_str() {
        "scroll_up" => (-SCROLL_STEP, Axis::Vertical),
        "scroll_down" => (SCROLL_STEP, Axis::Vertical),
        "scroll_left" => (-SCROLL_STEP, Axis::Horizontal),
        "scroll_right" => (SCROLL_STEP, Axis::Horizontal),
        _ => return None,
    })
}

pub fn scroll(enigo: &mut Enigo, length: i32, axis: Axis) {
    if let Err(e) = enigo.scroll(length, axis) {
        error!("enigo scroll length={length} axis={axis:?}: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scroll_directions() {
        assert_eq!(
            parse_scroll("scroll_up"),
            Some((-SCROLL_STEP, Axis::Vertical))
        );
        assert_eq!(
            parse_scroll("scroll_down"),
            Some((SCROLL_STEP, Axis::Vertical))
        );
        assert_eq!(
            parse_scroll("scroll_left"),
            Some((-SCROLL_STEP, Axis::Horizontal))
        );
        assert_eq!(
            parse_scroll("scroll_right"),
            Some((SCROLL_STEP, Axis::Horizontal))
        );
    }

    #[test]
    fn is_case_insensitive() {
        assert!(parse_scroll("Scroll_Up").is_some());
        assert!(parse_scroll("SCROLL_DOWN").is_some());
    }

    #[test]
    fn rejects_keyboard_and_unknown_tokens() {
        // Keyboard tokens must not be claimed by the mouse parser.
        for kbd in ["up", "down", "left", "right", "return", "a", "5"] {
            assert!(parse_scroll(kbd).is_none(), "should not match '{kbd}'");
        }
        // Mouse-click tokens were dropped (no cursor positioning support).
        for dropped in ["mouse_left", "mouse_right", "mouse_middle"] {
            assert!(
                parse_scroll(dropped).is_none(),
                "should not match '{dropped}'"
            );
        }
        for bad in ["", "scroll", "scroll_diagonal"] {
            assert!(parse_scroll(bad).is_none(), "should not match '{bad}'");
        }
    }
}
