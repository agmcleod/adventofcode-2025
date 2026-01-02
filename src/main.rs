use std::fmt::Display;
use std::fs;
use std::io::Result;

use clap::{Parser, ValueEnum};

mod day1;

#[derive(Clone, PartialEq, ValueEnum)]
enum Part {
    One,
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Part::One => "one",
            Part::Two => "two",
        };

        write!(f, "{}", value)
    }
}

#[derive(Parser)]
struct AocArgs {
    #[arg(short, long)]
    day: u8,
    #[arg(short, long, default_value_t = Part::One)]
    part: Part,
}

fn main() -> Result<()> {
    let args = AocArgs::parse();

    match args.day {
        1 => {
            let input = fs::read_to_string("day1.txt")?;
            if args.part == Part::Two {
                day1::solve_p2(&input);
            } else {
                day1::solve_p1(&input);
            }
        }
        _ => println!("Unrecognized day"),
    }

    Ok(())
}
