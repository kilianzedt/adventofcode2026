pub(crate) mod day1;
pub(crate) mod day2;

use std::fmt::Error;

pub(crate) trait Challenge {
    fn solve(&self, input: &str) -> Result<String, Error>;
}