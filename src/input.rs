use winit::keyboard::KeyCode;

pub fn key_to_finger(key: KeyCode) -> Option<usize> {
    // Right hand is 0-4 and left hand is 5-9, both from thumb to pinky.
    match key {
        KeyCode::KeyQ => Some(9),
        KeyCode::KeyW => Some(8),
        KeyCode::KeyE => Some(7),
        KeyCode::KeyR => Some(6),
        KeyCode::KeyC => Some(5),
        KeyCode::KeyP => Some(4),
        KeyCode::KeyO => Some(3),
        KeyCode::KeyI => Some(2),
        KeyCode::KeyU => Some(1),
        KeyCode::KeyM => Some(0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_finger_has_its_key() {
        let cases = [
            // Right hand, thumb to pinky.
            (KeyCode::KeyM, 0),
            (KeyCode::KeyU, 1),
            (KeyCode::KeyI, 2),
            (KeyCode::KeyO, 3),
            (KeyCode::KeyP, 4),
            // Left hand, thumb to pinky.
            (KeyCode::KeyC, 5),
            (KeyCode::KeyR, 6),
            (KeyCode::KeyE, 7),
            (KeyCode::KeyW, 8),
            (KeyCode::KeyQ, 9),
        ];

        for (key, finger) in cases {
            assert_eq!(key_to_finger(key), Some(finger), "key: {key:?}");
        }
    }

    #[test]
    fn other_keys_have_no_finger() {
        // Neighbours of the finger keys, plus keys the controls will use.
        let keys = [
            KeyCode::KeyA,
            KeyCode::KeyT,
            KeyCode::KeyY,
            KeyCode::KeyV,
            KeyCode::KeyB,
            KeyCode::Digit1,
            KeyCode::Space,
            KeyCode::Tab,
            KeyCode::ArrowUp,
            KeyCode::Backspace,
        ];

        for key in keys {
            assert_eq!(key_to_finger(key), None, "key: {key:?}");
        }
    }
}
