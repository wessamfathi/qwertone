use crate::parsing::*;

struct Fingers {
    finger_notes: [Vec<Note>; 10],
    finished_notes: [usize; 10],
    held_keys: [Option<u8>; 10],
}

impl Fingers {
    fn get_piano_key(&self, finger: usize) -> Option<u8> {
        let notes = &self.finger_notes[finger];
        notes
            .get(self.finished_notes[finger])
            .or(notes.last())
            .map(|note| pitch_to_key_number(&note.pitch))
    }

    fn new(piece: &Piece) -> Self {
        Self {
            finger_notes: split_notes(piece),
            finished_notes: [0; 10],
            held_keys: [None; 10],
        }
    }

    fn press(&mut self, finger: usize) -> Option<u8> {
        if self.held_keys[finger].is_some() {
            return None;
        }

        self.held_keys[finger] = self.get_piano_key(finger);
        self.held_keys[finger]
    }

    fn release(&mut self, finger: usize) -> Option<u8> {
        self.held_keys[finger].take()
    }
}

fn split_notes(piece: &Piece) -> [Vec<Note>; 10] {
    let mut finger_notes: [Vec<Note>; 10] = Default::default();

    for note in &piece.notes {
        let delta = match note.hand {
            Hand::Right => 0,
            Hand::Left => 5,
        };

        finger_notes[(delta + note.finger - 1) as usize].push(*note);
    }

    finger_notes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece_with_notes(notes: &str) -> Piece {
        parse_piece(&format!("title Test\ntempo 100\ntime 4/4\n{notes}")).unwrap()
    }

    #[test]
    fn split_keeps_all_notes_of_a_finger_in_order() {
        // Another finger plays in between, so the two notes are not neighbours.
        let piece = piece_with_notes("0 1 E4 R 3\n1 1 F4 R 4\n2 1 G4 R 3");
        let fingers = split_notes(&piece);

        assert_eq!(fingers[2], vec![piece.notes[0], piece.notes[2]]);
        assert_eq!(fingers[3], vec![piece.notes[1]]);
    }

    #[test]
    fn split_gives_each_finger_its_own_slot() {
        // Right hand is 0-4 and left hand is 5-9, both from thumb to pinky.
        let cases = [
            ("R 1", 0),
            ("R 2", 1),
            ("R 3", 2),
            ("R 4", 3),
            ("R 5", 4),
            ("L 1", 5),
            ("L 2", 6),
            ("L 3", 7),
            ("L 4", 8),
            ("L 5", 9),
        ];

        for (finger, slot) in cases {
            let piece = piece_with_notes(&format!("0 1 C4 {finger}"));
            let fingers = split_notes(&piece);

            for (i, notes) in fingers.iter().enumerate() {
                let expected = if i == slot { 1 } else { 0 };
                assert_eq!(notes.len(), expected, "finger: {finger}, slot: {i}");
            }
        }
    }

    #[test]
    fn split_piece_without_notes() {
        let fingers = split_notes(&piece_with_notes(""));

        assert!(fingers.iter().all(|notes| notes.is_empty()));
    }

    #[test]
    fn split_ode_to_joy_keeps_every_note() {
        let piece = parse_piece(include_str!("../pieces/ode_to_joy.txt")).unwrap();
        let fingers = split_notes(&piece);

        let total: usize = fingers.iter().map(|notes| notes.len()).sum();
        assert_eq!(total, 62);
    }

    #[test]
    fn piano_key_follows_finished_notes() {
        let piece = piece_with_notes("0 1 E4 R 3\n1 1 G4 R 3");
        let mut fingers = Fingers::new(&piece);

        // E4 is key 64 and G4 is key 67. With no notes left, the finger stays on its last key.
        for (finished, key) in [(0, 64), (1, 67), (2, 67)] {
            fingers.finished_notes[2] = finished;
            assert_eq!(
                fingers.get_piano_key(2),
                Some(key),
                "finished notes: {finished}"
            );
        }
    }

    #[test]
    fn piano_key_is_separate_for_each_finger() {
        let piece = piece_with_notes("0 1 C4 R 1\n0 1 C3 L 5\n1 1 D4 R 1\n1 1 D3 L 5");
        let mut fingers = Fingers::new(&piece);

        // Only the right thumb moves on, so the left pinky must stay on C3.
        fingers.finished_notes[0] = 1;

        assert_eq!(fingers.get_piano_key(0), Some(62));
        assert_eq!(fingers.get_piano_key(9), Some(48));
    }

    #[test]
    fn piano_key_of_unused_finger_is_none() {
        let fingers = Fingers::new(&piece_with_notes("0 1 E4 R 3"));

        for finger in [0, 1, 3, 4, 5, 6, 7, 8, 9] {
            assert_eq!(fingers.get_piano_key(finger), None, "finger: {finger}");
        }
    }
}
