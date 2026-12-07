#[derive(Debug, PartialEq)]
enum Hand {
    Right,
    Left,
}

#[derive(Debug, PartialEq)]
struct Note {
    beat: f64,
    length: f64,
    pitch: Pitch,
    hand: Hand,
    finger: u8,
}

#[derive(Debug, PartialEq)]
struct Pitch {
    letter: Letter,
    accidental: Accidental,
    octave: u8,
}

#[derive(Debug, PartialEq)]
enum Letter {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
}

#[derive(Debug, PartialEq)]
enum Accidental {
    Natural,
    Sharp,
    Flat,
}

fn parse_pitch(input: &str) -> Option<Pitch> {
    let letter = match input.chars().nth(0).ok_or("Missing pitch letter").ok()? {
        'A' => Letter::A,
        'B' => Letter::B,
        'C' => Letter::C,
        'D' => Letter::D,
        'E' => Letter::E,
        'F' => Letter::F,
        'G' => Letter::G,
        _ => return None,
    };

    let mut octave = 0;
    let mut octave_set = false;

    let accidental = match input
        .chars()
        .nth(1)
        .ok_or("Missing pitch accidental")
        .ok()?
    {
        '#' => Accidental::Sharp,
        'b' => Accidental::Flat,
        '0'..='8' => {
            octave_set = true;
            octave = input.chars().nth(1).unwrap().to_digit(10)?;
            Accidental::Natural
        }
        _ => return None,
    };

    if octave_set == false {
        octave = match input.chars().nth(2).ok_or("Missing octave").ok()? {
            '0'..'8' => input.chars().nth(2).unwrap().to_digit(10)?,
            _ => return None,
        };
    }

    Some(Pitch {
        letter,
        accidental,
        octave: octave as u8,
    })
}

fn parse(line: &str) -> Result<Note, String> {
    let mut split = line.split_whitespace();

    let beat: f64 = split
        .next()
        .ok_or("Missing beat")?
        .parse()
        .ok()
        .ok_or("Invalid beat")?;
    if beat < 0.0 || !beat.is_finite() {
        return Err("Invalid beat, should be positive and non-nan or inf".to_string());
    }
    let length: f64 = split
        .next()
        .ok_or("Missing length")?
        .parse()
        .ok()
        .ok_or("Invalid length")?;
    if length <= 0.0 || !length.is_finite() {
        return Err("Invalid length, should be positive and non-nan or inf".to_string());
    }
    let str_pitch = split.next().ok_or("Missing pitch")?;
    let pitch = parse_pitch(str_pitch).ok_or("Invalid pitch")?;

    let hand = match split.next().ok_or("Missing hand")? {
        "L" => Hand::Left,
        "R" => Hand::Right,
        _ => return Err("Wrong hand!".to_string()),
    };
    let finger = split
        .next()
        .ok_or("Missing finger")?
        .parse()
        .ok()
        .ok_or("Invalid finger")?;
    if finger > 5 || finger < 1 {
        return Err("Invalid finger, should be between 1-5".to_string());
    }

    if split.next().is_some() {
        return Err("Too many inputs".to_string());
    }

    Ok(Note {
        beat,
        length,
        pitch,
        hand,
        finger,
    })
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_note(
        beat: f64,
        length: f64,
        letter: Letter,
        accidental: Accidental,
        octave: u8,
        hand: Hand,
        finger: u8,
    ) -> Note {
        Note {
            beat,
            length,
            pitch: Pitch {
                letter,
                accidental,
                octave,
            },
            hand,
            finger,
        }
    }

    #[test]
    fn parse_line_full() {
        let result = parse("0 1 E4 R 3");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_line_two() {
        let result = parse("8 4 C3 L 5");
        let expected = make_note(8.0, 4.0, Letter::C, Accidental::Natural, 3, Hand::Left, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_two_digit_beat() {
        let result = parse("12 2 C4 R 1");
        let expected = make_note(12.0, 2.0, Letter::C, Accidental::Natural, 4, Hand::Right, 1);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_fractions() {
        let result = parse("2.5 0.5 D4 R 2");
        let expected = make_note(2.5, 0.5, Letter::D, Accidental::Natural, 4, Hand::Right, 2);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_sharp() {
        let result = parse("3 1 F#4 R 4");
        let expected = make_note(3.0, 1.0, Letter::F, Accidental::Sharp, 4, Hand::Right, 4);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_flat() {
        let result = parse("3 1 Bb3 L 2");
        let expected = make_note(3.0, 1.0, Letter::B, Accidental::Flat, 3, Hand::Left, 2);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_lowest_key() {
        let result = parse("0 1 A0 L 5");
        let expected = make_note(0.0, 1.0, Letter::A, Accidental::Natural, 0, Hand::Left, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_highest_key() {
        let result = parse("0 1 C8 R 5");
        let expected = make_note(0.0, 1.0, Letter::C, Accidental::Natural, 8, Hand::Right, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_extra_spaces() {
        let result = parse("  0   1  E4  R  3  ");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_tabs() {
        let result = parse("0\t1\tE4\tR\t3");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    fn assert_all_rejected(inputs: &[&str]) {
        for input in inputs {
            assert!(parse(input).is_err(), "should be rejected: {input:?}");
        }
    }

    #[test]
    fn reject_wrong_field_count() {
        assert_all_rejected(&["", "   ", "0 1 E4 R", "0 1 E4 R 3 9"]);
    }

    #[test]
    fn reject_bad_beat() {
        assert_all_rejected(&["x 1 E4 R 3", "-1 1 E4 R 3", "nan 1 E4 R 3", "inf 1 E4 R 3"]);
    }

    #[test]
    fn reject_bad_length() {
        assert_all_rejected(&[
            "0 x E4 R 3",
            "0 0 E4 R 3",
            "0 -1 E4 R 3",
            "0 nan E4 R 3",
            "0 inf E4 R 3",
        ]);
    }

    #[test]
    fn reject_bad_pitch() {
        assert_all_rejected(&[
            "0 1 H4 R 3",
            "0 1 E R 3",
            "0 1 4E R 3",
            "0 1 E##4 R 3",
            "0 1 e4 R 3",
        ]);
    }

    #[test]
    #[ignore = "needs the pitch-to-key-number conversion from step 3"]
    fn reject_pitch_outside_piano() {
        assert_all_rejected(&["0 1 E9 R 3", "0 1 G#0 L 5"]);
    }

    #[test]
    fn reject_bad_hand() {
        assert_all_rejected(&["0 1 E4 X 3", "0 1 E4 r 3", "0 1 E4 RL 3"]);
    }

    #[test]
    fn reject_bad_finger() {
        assert_all_rejected(&[
            "0 1 E4 R 0",
            "0 1 E4 R 6",
            "0 1 E4 R 3.5",
            "0 1 E4 R three",
            "0 1 E4 R -1",
        ]);
    }
}
