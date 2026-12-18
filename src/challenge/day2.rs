use std::collections::HashMap;

use crate::resource::resource;
use crate::challenge::{ Challenge, Error };

pub(crate) struct Day2 {
    pub(crate) map: &'static str,
}

impl Day2 {
    fn run_robot(&self, input: &str) -> usize {
        let mut next_position: usize = 0;
        let input_list: Vec<char> = input.chars().collect();

        let mut position: usize = 1;
        let map_list: Vec<char> = self.map.chars().collect();

        let mut steps: usize = 0;

        loop {
            let next_target: &char = &input_list[next_position];
            let current_station: &char = &map_list[position];

            if *current_station == *next_target {
                next_position += 1;
            } 

            position = ( position + 1 ) % self.map.len();

            steps += 1;

            if next_position == input_list.len() {
                break;
            }
        }

        steps
    }

    fn reorder_program(&self, input: &str) -> String {

        let mut map_list:Vec<char> = self.map.chars().collect();
        map_list.rotate_left(1);
        map_list.reverse();

        let rank_list: Vec<(char, usize)> = map_list.into_iter().zip(0..input.len()).collect();

        let mut rank_map:HashMap<char, usize> = HashMap::new();

        rank_list.iter().for_each(| &(c, s) | { rank_map.insert(c, s); });

        let mut ordered_input: Vec<char> = input.chars().collect();

        ordered_input.sort_by_key(|c| rank_map.get(c));

        ordered_input.iter().collect()
    }
}

impl Default for Day2 {
    fn default() -> Self {
        Self { map: resource!("day_2_map.txt") }
    }
}

impl Challenge for Day2 {
    fn solve(&mut self, input: &str) -> Result<(String, String), Error> {

        let result1 = self.run_robot(input);

        let input2 = self.reorder_program(input);

        let result2 = self.run_robot(&input2);
        
        Ok((result1.to_string(), result2.to_string()))
    }
}