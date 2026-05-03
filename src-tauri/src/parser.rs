//! Parses raw BLE notification frames from the Elite SQUARE controller.
//!
//! Each notification carries a 4-byte big-endian bitmask at offset 3 where
//! every bit identifies one button. Multiple bits can be set at once when
//! several buttons are held simultaneously (chords).

/// One of the 20 buttons of the Elite SQUARE controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    Up,
    Left,
    Down,
    Right,
    Square,
    X,
    Triangle,
    Circle,
    Y,
    Z,
    A,
    B,
    LeftShift1,
    LeftShift2,
    LeftCampagnolo,
    LeftBrake,
    RightShift1,
    RightShift2,
    RightCampagnolo,
    RightBrake,
}

impl Button {
    /// Single-bit value identifying this button in the controller's bitmask.
    pub const fn bit(self) -> u32 {
        match self {
            Self::Up => 0x00000200,
            Self::Left => 0x00000100,
            Self::Down => 0x00000800,
            Self::Right => 0x00000400,
            Self::Square => 0x00001000,
            Self::X => 0x00002000,
            Self::Triangle => 0x10000000,
            Self::Circle => 0x20000000,
            Self::Y => 0x02000000,
            Self::Z => 0x04000000,
            Self::A => 0x01000000,
            Self::B => 0x08000000,
            Self::LeftShift1 => 0x00000002,
            Self::LeftShift2 => 0x00000001,
            Self::LeftCampagnolo => 0x00008000,
            Self::LeftBrake => 0x00004000,
            Self::RightShift1 => 0x00020000,
            Self::RightShift2 => 0x00010000,
            Self::RightCampagnolo => 0x80000000,
            Self::RightBrake => 0x40000000,
        }
    }

    pub fn from_bit(bit: u32) -> Option<Self> {
        Some(match bit {
            0x00000200 => Self::Up,
            0x00000100 => Self::Left,
            0x00000800 => Self::Down,
            0x00000400 => Self::Right,
            0x00001000 => Self::Square,
            0x00002000 => Self::X,
            0x10000000 => Self::Triangle,
            0x20000000 => Self::Circle,
            0x02000000 => Self::Y,
            0x04000000 => Self::Z,
            0x01000000 => Self::A,
            0x08000000 => Self::B,
            0x00000002 => Self::LeftShift1,
            0x00000001 => Self::LeftShift2,
            0x00008000 => Self::LeftCampagnolo,
            0x00004000 => Self::LeftBrake,
            0x00020000 => Self::RightShift1,
            0x00010000 => Self::RightShift2,
            0x80000000 => Self::RightCampagnolo,
            0x40000000 => Self::RightBrake,
            _ => return None,
        })
    }

    /// Yields each known button whose bit is set in `mask`.
    pub fn iter_mask(mask: u32) -> impl Iterator<Item = Button> {
        (0..32).filter_map(move |i| {
            let bit = 1u32 << i;
            if mask & bit != 0 {
                Self::from_bit(bit)
            } else {
                None
            }
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Left => "Left",
            Self::Down => "Down",
            Self::Right => "Right",
            Self::X => "X",
            Self::Triangle => "Triangle",
            Self::Circle => "Circle",
            Self::Square => "Square",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::A => "A",
            Self::B => "B",
            Self::LeftShift1 => "LeftShift1",
            Self::LeftShift2 => "LeftShift2",
            Self::LeftCampagnolo => "LeftCampagnolo",
            Self::LeftBrake => "LeftBrake",
            Self::RightShift1 => "RightShift1",
            Self::RightShift2 => "RightShift2",
            Self::RightCampagnolo => "RightCampagnolo",
            Self::RightBrake => "RightBrake",
        }
    }
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// State transition reported by [`Parser::process`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A button just transitioned from released to pressed.
    Pressed(Button),
    /// All buttons are now released.
    Released,
}

const CODE_OFFSET: usize = 3;
const CODE_END: usize = 7;

/// Decodes the 4-byte button bitmask at offset 3 of a notification frame.
/// Returns 0 if the frame is too short.
pub fn extract_mask(bytes: &[u8]) -> u32 {
    if bytes.len() < CODE_END {
        return 0;
    }
    u32::from_be_bytes([
        bytes[CODE_OFFSET],
        bytes[CODE_OFFSET + 1],
        bytes[CODE_OFFSET + 2],
        bytes[CODE_OFFSET + 3],
    ])
}

/// Stateful parser that tracks which buttons are currently held and emits
/// transitions: a `Pressed(b)` for every button newly added to the set,
/// and a single `Released` once the set becomes empty. Releases of
/// individual buttons while others remain held emit no event.
#[derive(Debug, Default)]
pub struct Parser {
    pressed_mask: u32,
}

impl Parser {
    pub fn new() -> Self {
        Self { pressed_mask: 0 }
    }

    pub fn process(&mut self, bytes: &[u8]) -> Vec<Event> {
        let new_mask = extract_mask(bytes);
        if new_mask == self.pressed_mask {
            return Vec::new();
        }
        let newly_pressed = new_mask & !self.pressed_mask;
        let was_pressed = self.pressed_mask != 0;
        self.pressed_mask = new_mask;

        let mut events: Vec<Event> = Button::iter_mask(newly_pressed)
            .map(Event::Pressed)
            .collect();
        if new_mask == 0 && was_pressed {
            events.push(Event::Released);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a 14-byte frame: 3-byte timestamp + 4-byte mask + 7-byte trailer.
    fn frame(timestamp: [u8; 3], code: [u8; 4], trailer: [u8; 7]) -> Vec<u8> {
        let mut v = Vec::with_capacity(14);
        v.extend_from_slice(&timestamp);
        v.extend_from_slice(&code);
        v.extend_from_slice(&trailer);
        v
    }

    const TS: [u8; 3] = [0x12, 0x34, 0x56];
    const TRAILER: [u8; 7] = [0xab, 0xcd, 0xef, 0x12, 0x34, 0x56, 0x78];

    const CODE_UP: [u8; 4] = [0x00, 0x00, 0x02, 0x00];
    const CODE_A: [u8; 4] = [0x01, 0x00, 0x00, 0x00];
    const CODE_NONE: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
    const CODE_BOTH_BRAKES: [u8; 4] = [0x40, 0x00, 0x40, 0x00];
    const CODE_LEFT_BRAKE: [u8; 4] = [0x00, 0x00, 0x40, 0x00];
    const CODE_RIGHT_BRAKE: [u8; 4] = [0x40, 0x00, 0x00, 0x00];

    #[test]
    fn button_bit_round_trips_through_from_bit() {
        let all = [
            Button::Up,
            Button::Left,
            Button::Down,
            Button::Right,
            Button::Square,
            Button::X,
            Button::Triangle,
            Button::Circle,
            Button::Y,
            Button::Z,
            Button::A,
            Button::B,
            Button::LeftShift1,
            Button::LeftShift2,
            Button::LeftCampagnolo,
            Button::LeftBrake,
            Button::RightShift1,
            Button::RightShift2,
            Button::RightCampagnolo,
            Button::RightBrake,
        ];
        for b in all {
            assert_eq!(Button::from_bit(b.bit()), Some(b), "{b}");
        }
    }

    #[test]
    fn from_bit_rejects_unknown_or_multi_bit_values() {
        assert_eq!(Button::from_bit(0), None);
        assert_eq!(Button::from_bit(0x40004000), None);
        assert_eq!(Button::from_bit(0xdeadbeef), None);
    }

    #[test]
    fn iter_mask_yields_all_set_buttons() {
        let mask = Button::LeftBrake.bit() | Button::RightBrake.bit();
        let v: Vec<Button> = Button::iter_mask(mask).collect();
        assert_eq!(v.len(), 2);
        assert!(v.contains(&Button::LeftBrake));
        assert!(v.contains(&Button::RightBrake));
    }

    #[test]
    fn extract_mask_decodes_typical_frame() {
        let f = frame(TS, CODE_UP, TRAILER);
        assert_eq!(extract_mask(&f), Button::Up.bit());
    }

    #[test]
    fn extract_mask_returns_zero_when_too_short() {
        assert_eq!(extract_mask(&[0x12, 0x34, 0x56]), 0);
    }

    #[test]
    fn parser_emits_pressed_on_first_known_button() {
        let mut p = Parser::new();
        let f = frame(TS, CODE_UP, TRAILER);
        assert_eq!(p.process(&f), vec![Event::Pressed(Button::Up)]);
    }

    #[test]
    fn parser_debounces_identical_frame() {
        let mut p = Parser::new();
        let f = frame(TS, CODE_UP, TRAILER);
        assert_eq!(p.process(&f), vec![Event::Pressed(Button::Up)]);
        assert_eq!(p.process(&f), Vec::<Event>::new());
        assert_eq!(p.process(&f), Vec::<Event>::new());
    }

    #[test]
    fn parser_reports_release_when_no_button_is_pressed() {
        let mut p = Parser::new();
        let pressed = frame(TS, CODE_UP, TRAILER);
        let released = frame(TS, CODE_NONE, TRAILER);
        assert_eq!(p.process(&pressed), vec![Event::Pressed(Button::Up)]);
        assert_eq!(p.process(&released), vec![Event::Released]);
        assert_eq!(p.process(&released), Vec::<Event>::new());
    }

    #[test]
    fn parser_handles_press_release_press_cycle() {
        let mut p = Parser::new();
        let up = frame(TS, CODE_UP, TRAILER);
        let none = frame(TS, CODE_NONE, TRAILER);
        assert_eq!(p.process(&up), vec![Event::Pressed(Button::Up)]);
        assert_eq!(p.process(&none), vec![Event::Released]);
        assert_eq!(p.process(&up), vec![Event::Pressed(Button::Up)]);
    }

    #[test]
    fn parser_emits_pressed_when_switching_buttons() {
        let mut p = Parser::new();
        assert_eq!(
            p.process(&frame(TS, CODE_UP, TRAILER)),
            vec![Event::Pressed(Button::Up)]
        );
        assert_eq!(
            p.process(&frame(TS, CODE_A, TRAILER)),
            vec![Event::Pressed(Button::A)]
        );
    }

    #[test]
    fn parser_ignores_timestamp_only_changes() {
        let mut p = Parser::new();
        let f1 = frame([0x12, 0x34, 0x56], CODE_UP, TRAILER);
        let f2 = frame([0x99, 0x99, 0x99], CODE_UP, TRAILER);
        assert_eq!(p.process(&f1), vec![Event::Pressed(Button::Up)]);
        assert_eq!(p.process(&f2), Vec::<Event>::new());
    }

    #[test]
    fn parser_ignores_trailer_changes() {
        let mut p = Parser::new();
        let f1 = frame(TS, CODE_UP, [0xab, 0xcd, 0xef, 0x12, 0x34, 0x56, 0x78]);
        let f2 = frame(TS, CODE_UP, [0xa0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(p.process(&f1), vec![Event::Pressed(Button::Up)]);
        assert_eq!(p.process(&f2), Vec::<Event>::new());
    }

    #[test]
    fn parser_treats_short_frame_as_released_only_when_buttons_were_held() {
        let mut p = Parser::new();
        // No button currently held → short frame should not emit Released.
        assert_eq!(p.process(&[0x12, 0x34]), Vec::<Event>::new());
        // After a press, a short frame (mask=0) reports release once.
        assert_eq!(
            p.process(&frame(TS, CODE_UP, TRAILER)),
            vec![Event::Pressed(Button::Up)]
        );
        assert_eq!(p.process(&[0x12, 0x34]), vec![Event::Released]);
    }

    #[test]
    fn parser_emits_press_for_second_button_added_to_chord() {
        let mut p = Parser::new();
        assert_eq!(
            p.process(&frame(TS, CODE_LEFT_BRAKE, TRAILER)),
            vec![Event::Pressed(Button::LeftBrake)]
        );
        // RightBrake added while LeftBrake is still held: only the new
        // button fires a Pressed; no Released until everything is let go.
        assert_eq!(
            p.process(&frame(TS, CODE_BOTH_BRAKES, TRAILER)),
            vec![Event::Pressed(Button::RightBrake)]
        );
    }

    #[test]
    fn parser_emits_two_presses_when_chord_appears_in_one_frame() {
        let mut p = Parser::new();
        let events = p.process(&frame(TS, CODE_BOTH_BRAKES, TRAILER));
        assert_eq!(events.len(), 2);
        assert!(events.contains(&Event::Pressed(Button::LeftBrake)));
        assert!(events.contains(&Event::Pressed(Button::RightBrake)));
    }

    #[test]
    fn parser_silent_when_one_button_of_chord_is_released() {
        let mut p = Parser::new();
        p.process(&frame(TS, CODE_BOTH_BRAKES, TRAILER));
        // Releasing only RightBrake: no event (LeftBrake still held).
        assert_eq!(
            p.process(&frame(TS, CODE_LEFT_BRAKE, TRAILER)),
            Vec::<Event>::new()
        );
        // Releasing the last one: Released fires.
        assert_eq!(
            p.process(&frame(TS, CODE_NONE, TRAILER)),
            vec![Event::Released]
        );
    }

    #[test]
    fn parser_does_not_repress_held_button_when_chord_partner_is_released() {
        let mut p = Parser::new();
        p.process(&frame(TS, CODE_BOTH_BRAKES, TRAILER));
        // LeftBrake released, RightBrake still held: no Pressed for RightBrake.
        assert_eq!(
            p.process(&frame(TS, CODE_RIGHT_BRAKE, TRAILER)),
            Vec::<Event>::new()
        );
    }

    #[test]
    fn button_display_matches_name() {
        assert_eq!(format!("{}", Button::LeftCampagnolo), "LeftCampagnolo");
        assert_eq!(Button::RightShift2.name(), "RightShift2");
    }
}
