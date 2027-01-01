mod challenge;
mod resource;

use clap::Parser;
use std::{ fs, path::PathBuf };

use crate::challenge::{ 
    Challenge, 
    day1::Day1, 
    day2::Day2, 
    day3::Day3,
    day4::Day4,
    day5::Day5,
};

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

    let mut chosen_day: Box<dyn Challenge> = match args.day {
        1 => Box::new(Day1::default()),
        2 => Box::new(Day2::default()),
        3 => Box::new(Day3::default()),
        4 => Box::new(Day4::default()),
        5 => Box::new(Day5::default()),
        _ => panic!("Challenge for this day is not implemeted yet!")
    };

    let (result1, result2) = match chosen_day.solve(&input) {
        Ok(result_value) => result_value,
        Err(error) => panic!("Unable to solve this challenge due to {error}")
    };

    println!("Results for day {}: \n\t1) {result1}\n\t2) {result2}", args.day);
}
