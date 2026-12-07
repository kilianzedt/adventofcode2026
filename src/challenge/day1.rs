use std::fmt::Error;
use std::collections::HashMap;

use crate::challenge::Challenge;

pub(crate) struct Day1;

impl Day1 {
    fn calculate_result(&self, nb_list: &Vec<(&u128, &u8)>) -> u128 {
        nb_list.get(..3).unwrap().iter().fold(1u128, | p, &(k, _) | p * k)
    }
}

impl Default for Day1 {
    fn default() -> Self {
        Self {  }
    }
}

impl Challenge for Day1 {

    fn solve(&self, input: &str) -> Result<String, Error> {

        let mut nb_counts = HashMap::<u128, u8>::new();

        input
            .split('\n')
            .filter(| e: &&str | !e.is_empty())
            .for_each(| e: &str | {
                let number:u128 = e.trim().parse().unwrap();
                if nb_counts.contains_key(&number) {
                    nb_counts.get_mut(&number).and_then(|e| Some(*e += 1) );
                } else {
                    nb_counts.insert(number, 0);
                }
            });

        // Collect the values map into a list
        let mut nb_list = nb_counts.iter().collect::<Vec<(&u128, &u8)>>();

        // Sort the list by value (count) descending
        nb_list.sort_by_key(| &(_, v) | *v );

        // Calculate the resutl for challenge 2
        let result2 = self.calculate_result(&nb_list);

        // Reverse the list
        nb_list.reverse();

        // Calculate the result for challenge 2
        let result1 = self.calculate_result(&nb_list);

        // Format and print result
        Ok(format!("challenge 1: {result1} and challenge 2: {result2}"))

    }
}