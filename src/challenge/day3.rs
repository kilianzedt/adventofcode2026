use std::{cmp::min, collections::HashSet, fmt::Error};

use crate::challenge::Challenge;

pub(crate) struct Day3;

impl Default for Day3 {
    fn default() -> Self {
        Self { }
    }
}

impl Challenge for Day3 {

    fn solve(&self, input: &str) -> Result<(String, String), Error> {

        let char_matrix:Vec<&str> = input.trim().split('\n').collect();
        let nb_rows = char_matrix.len();
        let nb_cols = char_matrix.get(0).unwrap().trim().len();

        let input_encoding: Vec<u8> = input.chars().filter(| &c | c != '\n' ).map(| c | if c == '#' { 1u8 } else { 0u8 }).collect();
        let n = input_encoding.len();

        let maximum_edge_length = min(nb_cols, nb_rows);

        let mut result1 = 0;

        for edge_length in 1 .. maximum_edge_length {

            let row_offset = nb_rows * edge_length;

            for row in 0 .. nb_rows - edge_length {
                let start_row_idx = row * nb_cols;
                for ptr in start_row_idx .. start_row_idx + nb_cols - edge_length {

                    let up_left = ptr;
                    let up_right = ptr + edge_length;
                    let bottom_left = ptr + row_offset;
                    let bottom_right = ptr + row_offset + edge_length; 

                    let is_pattern= input_encoding[up_left] * 
                        input_encoding[up_right] * 
                        input_encoding[bottom_left] * 
                        input_encoding[bottom_right]; 

                    result1 += is_pattern as usize;
                }
            }
        }

        let mut result2 = 0;

        let mut square_already_added: HashSet<[usize;4]> = HashSet::new();

        for ptr1 in 0 .. n {
            if input_encoding[ptr1] == 0 {
                continue;
            }

            for ptr2 in ptr1 + 1 .. min(maximum_edge_length * nb_cols, n) {

                if input_encoding[ptr2] == 0 {
                    continue;
                }

                // Decompose pointers into coordinates
                let (x1, y1) = (ptr1 % nb_cols, ptr1 / nb_rows);
                let (x2, y2) = (ptr2 % nb_cols, ptr2 / nb_rows);

                let (g1, g2) = (x1 as i32 - x2 as i32, y1 as i32 - y2 as i32);

                let offset: usize = g2.abs() as usize + g1.abs() as usize * nb_rows;
                let ptr3: usize = ptr1 + offset;
                let ptr4: usize = ptr2 + offset;

                let mut ptr_list = vec![ptr1, ptr2, ptr3, ptr4];
                ptr_list.sort();
                let ptr_array:[usize; 4] = ptr_list.try_into().unwrap();

                if ptr3 >= n || ptr4 >= n || ptr2 == ptr3 || square_already_added.contains(&ptr_array) {
                    continue;
                }

                square_already_added.insert(ptr_array);

                let is_pattern = (
                    input_encoding[ptr3] * 
                    input_encoding[ptr4]
                ) as usize;

                if is_pattern == 1 {
                    println!("{x1} {y1} {x2} {y2}");
                    println!("{ptr1} {ptr2} {ptr3} {ptr4}");
                    println!("{offset}");
                }

                result2 += is_pattern;

            }
        }
        
        Ok((result1.to_string(), result2.to_string()))
    }
}