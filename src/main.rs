#[derive(Debug, PartialEq)]
enum Hand {
    Right,
    Left,
}

#[derive(Debug, PartialEq)]
struct Note {
    beat: f64,
    length: f64,
    pitch: String,
    hand: Hand,
    finger: u8,
}

fn parse(line: &str) -> Result<Note, String> {
    let mut split = line.split_whitespace();

    let beat = split.next().ok_or("Missing beat")?.parse().ok().ok_or("Invalid beat")?;
    let length = split.next().ok_or("Missing length")?.parse().ok().ok_or("Invalid length")?;
    let pitch = split.next().ok_or("Missing pitch")?.to_string();
    let hand = match split.next().ok_or("Missing hand")? {
        "L" => Hand::Left,
        "R" => Hand::Right,
        _ => return Err("Wrong hand!".to_string()),
    };
    let finger = split.next().ok_or("Missing finger")?.parse().ok().ok_or("Invalid finger")?;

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

    #[test]
    fn parse_line_full() {
        let result = parse("0 1 E4 R 3");
        let expected = Note {
            beat: 0.0,
            length: 1.0,
            pitch: "E4".to_string(),
            hand: Hand::Right,
            finger: 3,
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_line_two() {
        let result = parse("8 4 C3 L 5");
        let expected = Note {
            beat: 8.0,
            length: 4.0,
            pitch: "C3".to_string(),
            hand: Hand::Left,
            finger: 5,
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_two_digit_beat() {
        let result = parse("12 2 C4 R 1");
        let expected = Note {
            beat: 12.0,
            length: 2.0,
            pitch: "C4".to_string(),
            hand: Hand::Right,
            finger: 1,
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_fractions() {
        let result = parse("2.5 0.5 D4 R 2");
        let expected = Note {
            beat: 2.5,
            length: 0.5,
            pitch: "D4".to_string(),
            hand: Hand::Right,
            finger: 2,
        };

        assert_eq!(result, Ok(expected));
    }
}
