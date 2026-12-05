mod challenge;
mod day1;

extern crate argparse;

use std::{env::args, fs, path::PathBuf};

use crate::challenge::Challenge;

fn main() {

    // Read program arguments.
    let arguments: Vec<String> = args().collect();

    // Read the input from the respective file.
    let input: String = fs::read_to_string(PathBuf::from("rsc").join(&arguments[1])).unwrap();

    let result = day1::Challenge1.solve(&input).unwrap();

    println!("{}", result);
}
