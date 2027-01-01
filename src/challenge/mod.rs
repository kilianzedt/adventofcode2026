pub(crate) mod error;
pub(crate) mod day1;
pub(crate) mod day2;
pub(crate) mod day3;
pub(crate) mod day4;
pub(crate) mod day5;

use crate::challenge::error::Error;

pub(crate) trait Challenge {
    fn solve(&mut self, input: &str) -> Result<(String, String), Error>;
}