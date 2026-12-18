use std::{cmp::min, collections::HashSet, ops::{Add, Div, Mul, Sub}};

use crate::challenge::{ Challenge, Error };

pub(crate) struct Day3 {
    square_already_added: HashSet<[usize;4]>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    nb_cols: usize,
    nb_rows: usize,

    x: f32,
    y: f32,
}

impl Point {

    fn from_ptr(nb_cols: usize, nb_rows: usize, ptr: usize) -> Point {
        let x = (ptr % nb_cols) as f32;
        let y = (ptr / nb_rows) as f32;

        Point { nb_cols, nb_rows, x, y }
    }

    fn to_ptr(self) -> usize {
        self.nb_rows * self.y as usize + self.x as usize
    }

    fn mirror(self) -> Point {
        Point {
            nb_cols: self.nb_cols,
            nb_rows: self.nb_rows,
            x: self.y,
            y: self.x
        }
    }

    fn distance(self, rhs: Point) -> (Point, usize) {
        let x_diff = self.x - rhs.x;
        let y_diff = self.y - rhs.y;
        (Point { nb_cols: self.nb_cols, nb_rows: self.nb_rows, x: x_diff, y: y_diff }, (x_diff.abs() + y_diff.abs()) as usize)
    }

    fn _has_decimal_place(self, val: f32) -> bool {
        (val * 10.).rem_euclid(10.) > 0.
    }

    fn is_out_of_bounds(self) -> bool {
        self.x as usize >= self.nb_cols || self.y as usize >= self.nb_rows || self.x < 0. || self.y < 0. 
            || self._has_decimal_place(self.x) || self._has_decimal_place(self.y)
    }

}

impl Sub<Point> for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            nb_cols: self.nb_cols, 
            nb_rows: self.nb_rows, 
            x: ( self.x - rhs.x ),
            y: ( self.y - rhs.y )
        }
    }
}

impl Add<Point> for Point {
    type Output = Self;

    fn add(self, rhs: Point) -> Self::Output {
        Self {
            nb_cols: self.nb_cols,
            nb_rows: self.nb_rows,
            x: (self.x + rhs.x),
            y: (self.y + rhs.y)
        }
    }
}

impl Mul<(f32, f32)> for Point {
    type Output = Self;

    fn mul(self, rhs: (f32, f32)) -> Self::Output {

        let (new_x, new_y) = rhs;
        Self {
            nb_cols: self.nb_cols, 
            nb_rows: self.nb_rows, 
            x: ( self.x * new_x ),
            y: ( self.y * new_y )
        }
    }
}

impl Div<f32> for Point {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self {
            nb_cols: self.nb_cols, 
            nb_rows: self.nb_rows, 
            x: ( self.x / rhs ),
            y: ( self.y / rhs )
        }
    }
}

impl Default for Day3 {
    fn default() -> Self {
        Self { square_already_added: HashSet::new() }
    }
}

impl Day3 {
    fn ptrs_to_array(&self, ptr1: usize, ptr2:usize, ptr3: usize, ptr4: usize) -> Result<[usize; 4], Vec<usize>> {
        let mut ptr_visited = vec![ptr1, ptr2, ptr3, ptr4];
        ptr_visited.sort();
        ptr_visited.dedup();
        ptr_visited.try_into()
    }
}

impl Challenge for Day3 {

    fn solve(&mut self, input: &str) -> Result<(String, String), Error> {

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


                    if is_pattern > 0 {
                        self.square_already_added.insert(self.ptrs_to_array(up_left, up_right, bottom_left, bottom_right).unwrap());
                    }
                    result1 += is_pattern as usize;
                }
            }
        }

        let mut result2 = result1;

        for ptr1 in 0 .. n {
            
            if input_encoding[ptr1] == 0 {
                continue;
            }

            for ptr2 in (ptr1 + 1 .. n).rev() {
                if input_encoding[ptr2] == 0 {
                    continue;
                }    

                let t: Point = Point::from_ptr(nb_cols, nb_rows, ptr1);
                let b: Point = Point::from_ptr(nb_cols, nb_rows, ptr2);

                let (distance_point, _) = t.distance(b);
                let half_distance_point = distance_point / 2.;
                let half_distance_point_mirrored = half_distance_point.mirror() * (-1., 1.);

                let center = b + half_distance_point;

                let l = center - half_distance_point_mirrored;
                let r = center + half_distance_point_mirrored;

                if r.is_out_of_bounds() || l.is_out_of_bounds() {
                    continue;
                }

                let mut square_pointer_array = [t.to_ptr(), b.to_ptr(), l.to_ptr(), r.to_ptr()];
                square_pointer_array.sort();

                if input_encoding[l.to_ptr()] * input_encoding[r.to_ptr()] == 0 || self.square_already_added.contains(&square_pointer_array) {
                    continue;
                }

                self.square_already_added.insert(square_pointer_array);

                result2 += 1;

            }
        }

        Ok((result1.to_string(), result2.to_string()))
    }
}