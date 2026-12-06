pub(crate) mod day1;

use std::fmt::Error;

pub(crate) trait Challenge {
    fn solve(&self, input: &str) -> Result<String, Error>;
}

pub(crate) struct Day1;
