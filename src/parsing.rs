#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Hand {
    Right,
    Left,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Note {
    beat: f64,
    length: f64,
    pub pitch: Pitch,
    pub hand: Hand,
    pub finger: u8,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Pitch {
    letter: Letter,
    accidental: Accidental,
    octave: u8,
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Letter {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Accidental {
    Natural,
    Sharp,
    Flat,
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, PartialEq)]
struct TimeSignature {
    top: u8,
    bottom: u8, // can only be 1, 2, 4, 8, or 16
}

#[derive(Debug, PartialEq)]
pub struct Piece {
    title: String,
    tempo: f64,
    time: TimeSignature,
    pub notes: Vec<Note>,
}

fn parse_pitch(input: &str) -> Option<Pitch> {
    let mut it = input.chars();

    let letter = match it.next()? {
        'A' => Letter::A,
        'B' => Letter::B,
        'C' => Letter::C,
        'D' => Letter::D,
        'E' => Letter::E,
        'F' => Letter::F,
        'G' => Letter::G,
        _ => return None,
    };

    let c = it.next();

    let (accidental, octave) = match c? {
        '#' => (Accidental::Sharp, it.next()),
        'b' => (Accidental::Flat, it.next()),
        _ => (Accidental::Natural, c),
    };

    let octave = octave?;
    if !('0'..='8').contains(&octave) {
        return None;
    }

    if it.next().is_some() {
        return None;
    }

    Some(Pitch {
        letter,
        accidental,
        octave: octave as u8 - b'0',
    })
}

fn parse_note(line: &str) -> Result<Note, String> {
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

    if !(21..=108).contains(&pitch_to_key_number(&pitch)) {
        return Err("Pitch outside piano range".to_string());
    }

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
    if !(1..=5).contains(&finger) {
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

pub fn parse_piece(input: &str) -> Result<Piece, Vec<LineError>> {
    let mut errors = Vec::new();
    let mut notes: Vec<Note> = Vec::with_capacity(input.lines().count());
    let mut title = None;
    let mut tempo = None;
    let mut time = None;

    for (i, line) in input.lines().enumerate() {
        let line = line.trim();
        let line_number = i + 1;

        if !line.is_empty() {
            let mut split = line.split_whitespace();

            match split.next().unwrap() {
                "title" => {
                    if !notes.is_empty() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Title must exist before any notes".to_string(),
                        });
                    } else if title.is_some() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Duplicate title".to_string(),
                        });
                    } else {
                        title = match line.strip_prefix("title").unwrap().trim() {
                            "" => {
                                errors.push(LineError {
                                    line: line_number,
                                    message: "Missing title".to_string(),
                                });
                                None
                            }
                            t => Some(t.to_string()),
                        };
                    }
                }
                "tempo" => {
                    if !notes.is_empty() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Tempo must exist before any notes".to_string(),
                        });
                    } else if tempo.is_some() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Duplicate tempo".to_string(),
                        });
                    } else {
                        match parse_tempo(split.next()) {
                            Ok(tempo_result) => {
                                if split.next().is_some() {
                                    errors.push(LineError {
                                        line: line_number,
                                        message: "Too many inputs for tempo".to_string(),
                                    });
                                } else {
                                    tempo = Some(tempo_result);
                                }
                            }
                            Err(error) => errors.push(LineError {
                                line: line_number,
                                message: error,
                            }),
                        }
                    }
                }
                "time" => {
                    if !notes.is_empty() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Time must exist before any notes".to_string(),
                        });
                    } else if time.is_some() {
                        errors.push(LineError {
                            line: line_number,
                            message: "Duplicate time".to_string(),
                        });
                    } else {
                        match parse_time(split.next()) {
                            Ok(time_result) => {
                                if split.next().is_some() {
                                    errors.push(LineError {
                                        line: line_number,
                                        message: "Too many inputs for time".to_string(),
                                    });
                                } else {
                                    time = Some(time_result)
                                }
                            }
                            Err(error) => errors.push(LineError {
                                line: line_number,
                                message: error,
                            }),
                        };
                    }
                }
                _ => match parse_note(line) {
                    Ok(note) => {
                        if notes.last().is_none_or(|last| last.beat <= note.beat) {
                            notes.push(note);
                        } else {
                            errors.push(LineError {
                                line: line_number,
                                message: "Notes are out of beat order".to_string(),
                            });
                        }
                    }
                    Err(error) => errors.push(LineError {
                        line: line_number,
                        message: error,
                    }),
                },
            }
        }
    }

    if title.is_none() {
        errors.push(LineError {
            line: 0,
            message: "No title found".to_string(),
        });
    }

    if tempo.is_none() {
        errors.push(LineError {
            line: 0,
            message: "No tempo found".to_string(),
        });
    }

    if time.is_none() {
        errors.push(LineError {
            line: 0,
            message: "No time found".to_string(),
        });
    }

    if !errors.is_empty() {
        Err(errors)
    } else {
        Ok(Piece {
            title: title.unwrap(),
            tempo: tempo.unwrap(),
            time: time.unwrap(),
            notes,
        })
    }
}

fn parse_tempo(tempo: Option<&str>) -> Result<f64, String> {
    let tempo: f64 = tempo
        .ok_or("Missing tempo")?
        .parse()
        .ok()
        .ok_or("Invalid tempo")?;

    if tempo <= 0.0 || !tempo.is_finite() {
        return Err("Invalid tempo, should be positive and non-nan or inf".to_string());
    }

    Ok(tempo)
}

fn parse_time(time: Option<&str>) -> Result<TimeSignature, String> {
    let mut split = time.ok_or("Missing time")?.split('/');

    let time_top = split.next().unwrap().parse().ok().ok_or("Invalid Top")?;

    if time_top == 0 {
        return Err("Invalid Top, should be non-zero".to_string());
    }

    let time_bottom: u8 = split
        .next()
        .ok_or("Missing Bottom")?
        .parse()
        .ok()
        .ok_or("Invalid Bottom")?;

    if split.next().is_some() {
        return Err("Invalid time format, must be only x/y".to_string());
    }

    match time_bottom {
        1 | 2 | 4 | 8 | 16 => (),
        _ => {
            return Err("Invalid Bottom, must only be 1, 2, 4, 8, or 16".to_string());
        }
    };

    Ok(TimeSignature {
        top: time_top,
        bottom: time_bottom,
    })
}

pub fn pitch_to_key_number(pitch: &Pitch) -> u8 {
    let mut key = match pitch.letter {
        Letter::C => 0,
        Letter::D => 2,
        Letter::E => 4,
        Letter::F => 5,
        Letter::G => 7,
        Letter::A => 9,
        Letter::B => 11,
    };

    key += 12 * (pitch.octave + 1);

    match pitch.accidental {
        Accidental::Flat => key - 1,
        Accidental::Natural => key,
        Accidental::Sharp => key + 1,
    }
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
        let result = parse_note("0 1 E4 R 3");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_line_two() {
        let result = parse_note("8 4 C3 L 5");
        let expected = make_note(8.0, 4.0, Letter::C, Accidental::Natural, 3, Hand::Left, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_two_digit_beat() {
        let result = parse_note("12 2 C4 R 1");
        let expected = make_note(12.0, 2.0, Letter::C, Accidental::Natural, 4, Hand::Right, 1);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_fractions() {
        let result = parse_note("2.5 0.5 D4 R 2");
        let expected = make_note(2.5, 0.5, Letter::D, Accidental::Natural, 4, Hand::Right, 2);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_sharp() {
        let result = parse_note("3 1 F#4 R 4");
        let expected = make_note(3.0, 1.0, Letter::F, Accidental::Sharp, 4, Hand::Right, 4);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_flat() {
        let result = parse_note("3 1 Bb3 L 2");
        let expected = make_note(3.0, 1.0, Letter::B, Accidental::Flat, 3, Hand::Left, 2);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_lowest_key() {
        let result = parse_note("0 1 A0 L 5");
        let expected = make_note(0.0, 1.0, Letter::A, Accidental::Natural, 0, Hand::Left, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_highest_key() {
        let result = parse_note("0 1 C8 R 5");
        let expected = make_note(0.0, 1.0, Letter::C, Accidental::Natural, 8, Hand::Right, 5);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_extra_spaces() {
        let result = parse_note("  0   1  E4  R  3  ");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_tabs() {
        let result = parse_note("0\t1\tE4\tR\t3");
        let expected = make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3);

        assert_eq!(result, Ok(expected));
    }

    fn assert_all_rejected(inputs: &[&str]) {
        for input in inputs {
            assert!(parse_note(input).is_err(), "should be rejected: {input:?}");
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
            "0 1 E9 R 3",
            "0 1 E R 3",
            "0 1 E44 R 3",
            "0 1 E4x R 3",
            "0 1 E#4# R 3",
            "0 1 4E R 3",
            "0 1 E##4 R 3",
            "0 1 e4 R 3",
            "0 1 E# R 3",
            "0 1 Eb R 3",
            "0 1 E#! R 3",
            "0 1 E#x R 3",
            "0 1 E#9 R 3",
        ]);
    }

    #[test]
    fn reject_pitch_outside_piano() {
        assert_all_rejected(&[
            "0 1 G#0 L 5", // key 20, one below the bottom key
            "0 1 Ab0 L 5", // key 20, spelled with a flat
            "0 1 C#8 R 3", // key 109, one above the top key
            "0 1 B8 R 3",  // key 119
        ]);
    }

    #[test]
    fn parse_pitch_at_piano_edges() {
        // A0 is key 21 and C8 is key 108: the first and last keys of a piano.
        for input in ["0 1 A0 L 5", "0 1 C8 R 5"] {
            assert!(parse_note(input).is_ok(), "should be accepted: {input:?}");
        }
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

    #[test]
    fn parse_two_lines() {
        let result = parse_piece("title title\ntime 4/4\ntempo 2\n0 1 C8 R 5\n1 2 A#4 L 4");
        let expected = Piece {
            title: "title".to_string(),
            time: TimeSignature { top: 4, bottom: 4 },
            tempo: 2.0,
            notes: vec![
                make_note(0.0, 1.0, Letter::C, Accidental::Natural, 8, Hand::Right, 5),
                make_note(1.0, 2.0, Letter::A, Accidental::Sharp, 4, Hand::Left, 4),
            ],
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_skips_empty_line() {
        let result = parse_piece("title title\ntime 4/4\ntempo 2\n0 1 C8 R 5\n\n1 2 A#4 L 4");
        let expected = Piece {
            title: "title".to_string(),
            time: TimeSignature { top: 4, bottom: 4 },
            tempo: 2.0,
            notes: vec![
                make_note(0.0, 1.0, Letter::C, Accidental::Natural, 8, Hand::Right, 5),
                make_note(1.0, 2.0, Letter::A, Accidental::Sharp, 4, Hand::Left, 4),
            ],
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn reject_bad_line() {
        assert_eq!(
            parse_piece("title title\ntime 4/4\ntempo 2\n\n0 1 C8 R 5\n1 2 A#4 L 4\nA2")
                .unwrap_err()[0]
                .line,
            7
        );
    }

    #[test]
    fn reject_two_lines() {
        assert_eq!(
            parse_piece("title title\ntime 4/4\ntempo 2\n\n0 1 C8 R 5\n1 2 A#S4 L 4\nA2")
                .unwrap_err()
                .len(),
            2
        );
    }

    // ---- Header: tempo value ----

    #[test]
    fn parse_tempo_whole() {
        assert_eq!(parse_tempo(Some("100")), Ok(100.0));
    }

    #[test]
    fn parse_tempo_fraction() {
        assert_eq!(parse_tempo(Some("72.5")), Ok(72.5));
    }

    #[test]
    fn reject_missing_tempo() {
        assert!(parse_tempo(None).is_err());
    }

    #[test]
    fn reject_bad_tempo() {
        for input in [
            "", "abc", "0", "-100", "inf", "-inf", "NaN", "nan", "100bpm",
        ] {
            assert!(
                parse_tempo(Some(input)).is_err(),
                "should be rejected: {input:?}"
            );
        }
    }

    // ---- Header: time value ----

    #[test]
    fn parse_time_values() {
        let cases = [
            ("4/4", 4, 4),
            ("3/4", 3, 4),
            ("6/8", 6, 8),
            ("12/8", 12, 8),
            ("2/2", 2, 2),
            ("1/1", 1, 1),
            ("7/16", 7, 16),
        ];

        for (input, top, bottom) in cases {
            assert_eq!(
                parse_time(Some(input)),
                Ok(TimeSignature { top, bottom }),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn reject_missing_time() {
        assert!(parse_time(None).is_err());
    }

    #[test]
    fn reject_bad_time() {
        let inputs = [
            "", "/", "4", "4/", "/4", "4-4", "4/4/4", "4//4", "0/4", "4/0", "a/4", "4/b", "4.5/4",
            "4/4.0", "-4/4", "4/-4", "4/3", "4/5", "4/12", "256/4",
        ];

        for input in inputs {
            assert!(
                parse_time(Some(input)).is_err(),
                "should be rejected: {input:?}"
            );
        }
    }

    // ---- Header: inside a whole piece ----

    fn first_error_line(input: &str) -> usize {
        parse_piece(input).unwrap_err()[0].line
    }

    #[test]
    fn parse_header_only() {
        let result = parse_piece("title Ode to Joy\ntempo 100\ntime 4/4");
        let expected = Piece {
            title: "Ode to Joy".to_string(),
            tempo: 100.0,
            time: TimeSignature { top: 4, bottom: 4 },
            notes: vec![],
        };

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn parse_title_keeps_all_words() {
        let piece = parse_piece("title Prelude No. 1 in C\ntempo 100\ntime 4/4").unwrap();

        assert_eq!(piece.title, "Prelude No. 1 in C");
    }

    #[test]
    fn parse_title_trims_outer_spaces() {
        let piece = parse_piece("title   Ode to Joy  \ntempo 100\ntime 4/4").unwrap();

        assert_eq!(piece.title, "Ode to Joy");
    }

    #[test]
    fn parse_header_any_order() {
        let piece = parse_piece("time 3/4\ntitle Waltz\ntempo 90").unwrap();

        assert_eq!(piece.title, "Waltz");
        assert_eq!(piece.tempo, 90.0);
        assert_eq!(piece.time, TimeSignature { top: 3, bottom: 4 });
    }

    #[test]
    fn parse_header_extra_whitespace() {
        let piece = parse_piece("  title Waltz\n\ttempo\t90\n time   3/4  ").unwrap();

        assert_eq!(piece.title, "Waltz");
        assert_eq!(piece.tempo, 90.0);
        assert_eq!(piece.time, TimeSignature { top: 3, bottom: 4 });
    }

    #[test]
    fn parse_header_blank_lines_between() {
        let piece = parse_piece("\ntitle Waltz\n\ntempo 90\n\ntime 3/4\n\n0 1 E4 R 3").unwrap();

        assert_eq!(piece.title, "Waltz");
        assert_eq!(piece.notes.len(), 1);
    }

    #[test]
    fn reject_empty_title() {
        assert_eq!(first_error_line("title\ntempo 100\ntime 4/4"), 1);
        assert_eq!(first_error_line("title    \ntempo 100\ntime 4/4"), 1);
    }

    #[test]
    fn reject_bad_tempo_line() {
        let lines = [
            "tempo",
            "tempo abc",
            "tempo 0",
            "tempo -100",
            "tempo 100 bpm",
        ];

        for line in lines {
            let input = format!("title Ode to Joy\n{line}\ntime 4/4");
            assert_eq!(first_error_line(&input), 2, "line: {line:?}");
        }
    }

    #[test]
    fn reject_bad_time_line() {
        let lines = ["time", "time 4", "time 4-4", "time 4 / 4", "time 4/4 extra"];

        for line in lines {
            let input = format!("title Ode to Joy\ntempo 100\n{line}");
            assert_eq!(first_error_line(&input), 3, "line: {line:?}");
        }
    }

    #[test]
    fn reject_two_bad_header_lines() {
        let errors = parse_piece("title Ode to Joy\ntempo abc\ntime 4-4").unwrap_err();

        assert_eq!(errors[0].line, 2);
        assert_eq!(errors[1].line, 3);
    }

    #[test]
    fn reject_wrong_keyword() {
        let lines = [
            "Title Ode to Joy",
            "TEMPO 100",
            "title: Ode to Joy",
            "tempo: 100",
            "time: 4/4",
            "composer Beethoven",
        ];

        for line in lines {
            let input = format!("title Ode to Joy\ntempo 100\ntime 4/4\n{line}");
            assert_eq!(first_error_line(&input), 4, "line: {line:?}");
        }
    }

    #[test]
    fn reject_bad_header_line_after_blank_lines() {
        assert_eq!(
            first_error_line("\n\ntitle Ode to Joy\n\ntempo abc\ntime 4/4"),
            5
        );
    }

    #[test]
    fn reject_missing_title() {
        let errors = parse_piece("tempo 100\ntime 4/4\n0 1 E4 R 3").unwrap_err();

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn reject_missing_tempo_field() {
        let errors = parse_piece("title Ode to Joy\ntime 4/4\n0 1 E4 R 3").unwrap_err();

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn reject_missing_time_field() {
        let errors = parse_piece("title Ode to Joy\ntempo 100\n0 1 E4 R 3").unwrap_err();

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn reject_empty_file() {
        assert_eq!(parse_piece("").unwrap_err().len(), 3);
        assert_eq!(parse_piece("\n  \n\t\n").unwrap_err().len(), 3);
    }

    #[test]
    fn reject_repeated_header_field() {
        let inputs = [
            "title Ode to Joy\ntitle Again\ntempo 100\ntime 4/4",
            "title Ode to Joy\ntempo 100\ntempo 120\ntime 4/4",
            "title Ode to Joy\ntime 4/4\ntime 3/4\ntempo 100",
        ];

        let lines = [2, 3, 3];

        for (i, input) in inputs.iter().enumerate() {
            assert_eq!(first_error_line(input), lines[i], "input: {input:?}");
        }
    }

    #[test]
    fn reject_header_after_note() {
        assert_eq!(
            first_error_line("title Ode to Joy\ntempo 100\n0 1 E4 R 3\ntime 4/4"),
            4
        );
    }

    // ---- Beat order ----

    #[test]
    fn reject_notes_out_of_beat_order() {
        // The blank line makes the file's line number differ from the note's position.
        let errors = parse_piece(
            "title Ode to Joy\ntempo 100\ntime 4/4\n\n0 1 E4 R 3\n2 1 F4 R 4\n1 1 G4 R 5",
        )
        .unwrap_err();

        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, 7);
    }

    #[test]
    fn parse_notes_on_same_beat() {
        let piece =
            parse_piece("title Ode to Joy\ntempo 100\ntime 4/4\n0 1 E4 R 3\n0 1 C3 L 5").unwrap();

        assert_eq!(
            piece.notes,
            vec![
                make_note(0.0, 1.0, Letter::E, Accidental::Natural, 4, Hand::Right, 3),
                make_note(0.0, 1.0, Letter::C, Accidental::Natural, 3, Hand::Left, 5),
            ]
        );
    }

    // ---- Built-in pieces ----

    #[test]
    fn parse_ode_to_joy() {
        let piece = parse_piece(include_str!("../pieces/ode_to_joy.txt")).unwrap();

        assert_eq!(piece.title, "Ode to Joy");
        assert_eq!(piece.tempo, 100.0);
        assert_eq!(piece.time, TimeSignature { top: 4, bottom: 4 });
        assert_eq!(piece.notes.len(), 62);

        // The melody is one note at a time, so each note must start exactly
        // where the one before it ends. This catches a mistyped beat or length.
        let mut expected_beat = 0.0;
        for (i, note) in piece.notes.iter().enumerate() {
            assert_eq!(
                note.beat,
                expected_beat,
                "note {} starts late or early",
                i + 1
            );
            expected_beat = note.beat + note.length;
        }

        // 16 bars of 4 beats.
        assert_eq!(expected_beat, 64.0);
    }

    // ---- Piano keys ----

    #[test]
    fn anchor_keys_to_number() {
        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::C,
                accidental: Accidental::Natural,
                octave: 4
            }),
            60
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::A,
                accidental: Accidental::Natural,
                octave: 4
            }),
            69
        );
    }

    #[test]
    fn edge_keys_to_number() {
        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::A,
                accidental: Accidental::Natural,
                octave: 0
            }),
            21
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::C,
                accidental: Accidental::Natural,
                octave: 8
            }),
            108
        );
    }

    #[test]
    fn accidentals_keys_to_number() {
        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::C,
                accidental: Accidental::Sharp,
                octave: 4
            }),
            61
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::D,
                accidental: Accidental::Flat,
                octave: 4
            }),
            61
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::E,
                accidental: Accidental::Sharp,
                octave: 4
            }),
            65
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::F,
                accidental: Accidental::Natural,
                octave: 4
            }),
            65
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::C,
                accidental: Accidental::Flat,
                octave: 4
            }),
            59
        );

        assert_eq!(
            pitch_to_key_number(&Pitch {
                letter: Letter::B,
                accidental: Accidental::Natural,
                octave: 3
            }),
            59
        );
    }
}
