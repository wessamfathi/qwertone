mod game;
mod input;
mod parsing;

use parsing::*;

fn main() {
    let lines = include_str!("../pieces/ode_to_joy.txt");

    let result = parse_piece(lines);

    match result {
        Ok(piece) => println!("Successfully parsed {} lines", piece.notes.len()),
        Err(errors) => {
            println!("Failed due to {} line(s) with errors", errors.len());
            for (i, e) in errors.iter().enumerate() {
                println!(
                    "Failed due to error {}/{} at line: {} with error: {}",
                    i + 1,
                    errors.len(),
                    e.line,
                    e.message
                );
            }
            std::process::exit(1);
        }
    };
}
