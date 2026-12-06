mod challenge;

extern crate argparse;

use std::{env::args, fs, path::PathBuf};

use crate::challenge::{Challenge, Day1};

fn main() {

    // Read program arguments.
    let arguments: Vec<String> = args().collect();

    // Read the input from the respective file.
    let input: String = fs::read_to_string(PathBuf::from("rsc").join(&arguments[1])).unwrap();

    let result = Day1{}.solve(&input).unwrap();

    println!("{}", result);
}
