use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

pub fn is_quit_shortcut(key: KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
        && (key.modifiers - KeyModifiers::SHIFT) == KeyModifiers::CONTROL
        && matches!(key.code, KeyCode::Char('c' | 'C' | '\u{0441}' | '\u{0421}'))
}

pub fn command_key(key: KeyEvent) -> Option<KeyCode> {
    if is_quit_shortcut(key) {
        return Some(KeyCode::Char('q'));
    }
    if key.kind == KeyEventKind::Release || !(key.modifiers - KeyModifiers::SHIFT).is_empty() {
        return None;
    }

    let shifted = key.modifiers.contains(KeyModifiers::SHIFT);
    let code = match key.code {
        KeyCode::Char(ch) => KeyCode::Char(positional_char(ch, shifted)),
        code => code,
    };
    if key.kind == KeyEventKind::Press
        || matches!(
            code,
            KeyCode::Up
                | KeyCode::Down
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::Char('j' | 'J' | 'k' | 'K' | '+' | '=' | ']' | '}' | '-' | '[' | '{')
        )
        || (!shifted && matches!(code, KeyCode::Left | KeyCode::Right))
    {
        Some(code)
    } else {
        None
    }
}

fn positional_char(ch: char, shifted: bool) -> char {
    const RU: &str = "\u{0439}\u{0446}\u{0443}\u{043A}\u{0435}\u{043D}\u{0433}\u{0448}\u{0449}\u{0437}\u{0445}\u{044A}\u{0444}\u{044B}\u{0432}\u{0430}\u{043F}\u{0440}\u{043E}\u{043B}\u{0434}\u{0436}\u{044D}\u{044F}\u{0447}\u{0441}\u{043C}\u{0438}\u{0442}\u{044C}\u{0431}\u{044E}\u{0451}";
    const EN: &[u8] = b"qwertyuiop[]asdfghjkl;'zxcvbnm,.\x60";

    let lower = ch.to_lowercase().next().unwrap_or(ch);
    if let Some(index) = RU.chars().position(|c| c == lower) {
        let mapped = EN[index] as char;
        if shifted || ch.is_uppercase() {
            mapped.to_ascii_uppercase()
        } else {
            mapped
        }
    } else if shifted {
        ch.to_ascii_uppercase()
    } else {
        ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(ch: char) -> Option<KeyCode> {
        command_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))
    }

    #[test]
    fn english_and_russian_keys_share_the_positional_matrix() {
        for (ru, en) in "\u{0439}\u{0446}\u{0443}\u{043A}\u{0435}\u{043D}\u{0433}\u{0448}\u{0449}\u{0437}\u{0445}\u{044A}\u{0444}\u{044B}\u{0432}\u{0430}\u{043F}\u{0440}\u{043E}\u{043B}\u{0434}\u{0436}\u{044D}\u{044F}\u{0447}\u{0441}\u{043C}\u{0438}\u{0442}\u{044C}\u{0431}\u{044E}\u{0451}"
            .chars()
            .zip("qwertyuiop[]asdfghjkl;'zxcvbnm,.\x60".chars())
        {
            assert_eq!(press(en), Some(KeyCode::Char(en)));
            assert_eq!(press(ru), press(en), "{ru} maps to {en}");
        }
    }

    #[test]
    fn uppercase_and_shifted_keys_keep_their_case() {
        for (raw, expected) in [
            ('s', 'S'),
            ('S', 'S'),
            ('\u{044B}', 'S'),
            ('\u{042B}', 'S'),
            ('D', 'D'),
            ('\u{0412}', 'D'),
            ('\u{0425}', '['),
            ('\u{042A}', ']'),
        ] {
            let key = KeyEvent::new(KeyCode::Char(raw), KeyModifiers::SHIFT);
            assert_eq!(command_key(key), Some(KeyCode::Char(expected)));
        }
        assert_eq!(press('\u{042B}'), press('S'));
        assert_eq!(press('\u{0412}'), press('D'));
    }

    #[test]
    fn punctuation_aliases_are_recognized_in_command_mode() {
        for (raw, expected) in [
            ('.', '.'),
            (',', ','),
            ('\u{0445}', '['),
            ('\u{044A}', ']'),
            ('\u{0425}', '['),
            ('\u{042A}', ']'),
            ('{', '{'),
            ('}', '}'),
        ] {
            assert_eq!(press(raw), Some(KeyCode::Char(expected)));
        }
    }

    #[test]
    fn only_declared_modified_commands_are_accepted() {
        for raw in ['c', 'C', '\u{0441}', '\u{0421}'] {
            let key = KeyEvent::new(KeyCode::Char(raw), KeyModifiers::CONTROL);
            assert!(is_quit_shortcut(key));
            assert_eq!(command_key(key), Some(KeyCode::Char('q')));
        }
        for modifiers in [
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ] {
            for key in [
                KeyCode::Char('\u{042B}'),
                KeyCode::Char('\u{0445}'),
                KeyCode::Char('.'),
                KeyCode::Enter,
            ] {
                assert_eq!(command_key(KeyEvent::new(key, modifiers)), None);
            }
        }
        let altgr_c = KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        );
        assert!(!is_quit_shortcut(altgr_c));
        assert_eq!(command_key(altgr_c), None);
    }

    #[test]
    fn repeat_is_reserved_for_motion_and_volume() {
        for (code, repeats) in [
            (KeyCode::Down, true),
            (KeyCode::Left, true),
            (KeyCode::Char('\u{043E}'), true),
            (KeyCode::PageUp, true),
            (KeyCode::Char('\u{0425}'), true),
            (KeyCode::Char('}'), true),
            (KeyCode::Enter, false),
            (KeyCode::Char('\u{044B}'), false),
            (KeyCode::Char('R'), false),
            (KeyCode::Char('\u{0412}'), false),
            (KeyCode::Char('.'), false),
            (KeyCode::Char(' '), false),
        ] {
            for (kind, allowed) in [
                (KeyEventKind::Press, true),
                (KeyEventKind::Repeat, repeats),
                (KeyEventKind::Release, false),
            ] {
                let key = KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind);
                assert_eq!(command_key(key).is_some(), allowed, "{key:?}");
            }
        }
        let next =
            KeyEvent::new_with_kind(KeyCode::Right, KeyModifiers::SHIFT, KeyEventKind::Repeat);
        assert_eq!(command_key(next), None);
        let quit = KeyEvent::new_with_kind(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
            KeyEventKind::Repeat,
        );
        assert_eq!(command_key(quit), None);
    }
}
