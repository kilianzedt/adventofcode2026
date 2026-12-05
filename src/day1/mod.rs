use std::fmt::Error;

use crate::challenge::Challenge;

pub(crate) struct Challenge1;

pub(crate) struct Challenge2;

impl Challenge for Challenge1 {

    fn solve(&self, input: &str) -> Result<String, Error> {

        println!("{}", input);

        Ok("finished".to_string())
    }
}

impl Challenge for Challenge2 {
    fn solve(&self, input: &str) -> Result<String, Error> {
        Err(Error)
    }
}