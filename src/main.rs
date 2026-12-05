#[derive(Debug, PartialEq)]
enum Hand {
    Right,
    Left,
}

#[derive(Debug, PartialEq)]
struct MusicLine {
    beat: f64,
    length: f64,
    note: String,
    hand: Hand,
    finger: u8,
}

fn parse(line: &str) -> MusicLine {
    let mut input = line.to_string();
    input = input.trim().to_string();
    assert!(!input.is_empty());

    let mut split = input.split_whitespace();

    let beat = split.next().unwrap().parse().unwrap();
    let length = split.next().unwrap().parse().unwrap();
    let note = split.next().unwrap().parse().unwrap();
    let hand = match split.next().unwrap() {
        "L" => Hand::Left,
        _ => Hand::Right,
    };
    let finger = split.next().unwrap().parse().unwrap();

    MusicLine {
        beat,
        length,
        note,
        hand,
        finger,
    }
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
        let expected = MusicLine {
            beat: 0.0,
            length: 1.0,
            note: "E4".to_string(),
            hand: Hand::Right,
            finger: 3,
        };

        assert_eq!(result, expected);
    }

    #[test]
    fn parse_line_two() {
        let result = parse("8 4 C3 L 5");
        let expected = MusicLine {
            beat: 8.0,
            length: 4.0,
            note: "C3".to_string(),
            hand: Hand::Left,
            finger: 5,
        };

        assert_eq!(result, expected);
    }

    #[test]
    fn parse_two_digit_beat() {
        let result = parse("12 2 C4 R 1");
        let expected = MusicLine {
            beat: 12.0,
            length: 2.0,
            note: "C4".to_string(),
            hand: Hand::Right,
            finger: 1,
        };

        assert_eq!(result, expected);
    }

    #[test]
    fn parse_fractions() {
        let result = parse("2.5 0.5 D4 R 2");
        let expected = MusicLine {
            beat: 2.5,
            length: 0.5,
            note: "D4".to_string(),
            hand: Hand::Right,
            finger: 2,
        };

        assert_eq!(result, expected);
    }
}
