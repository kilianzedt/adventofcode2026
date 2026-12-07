mod challenge;

use clap::Parser;
use std::{ fs, path::PathBuf };

use crate::challenge::{ Challenge, day1::Day1, day2::Day2 };

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Arg {
    /// Day of challenge
    #[arg(short, long)]
    day: u8,
}

fn main() {        

    let args = Arg::parse();

    // Read the input from the respective file.
    let input: String = fs::read_to_string(PathBuf::from("rsc").join(&format!("input_{}.txt", args.day))).unwrap();

    let chosen_day: Box<dyn Challenge> = match args.day {
        1 => Box::new(Day1::default()),
        2 => Box::new(Day2::default()),
        _ => panic!("Challenge for this day is not implemeted yet!")
    };

    let result = match chosen_day.solve(&input) {
        Ok(result_value) => result_value,
        Err(error) => panic!("Unable to solve this challenge due to {error}")
    };
    

    println!("Finished challenges for day {}: {}", args.day, result);
}
