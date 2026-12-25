use crate::challenge::{Challenge, error::Error};

pub(crate) struct Day4;

#[derive(Debug)]
struct Barcode<'a> {
    unreadable: &'a str,
    length: usize,
}

impl <'a> Barcode<'a> {
    fn from_str(barcode_str: &'a str) -> Self {
        Barcode {
            unreadable: barcode_str,
            length: barcode_str.len(),
        }
    }

    fn split(&self, n: usize) -> &'a str {

        let mut result: Vec<&'a str> = Vec::new();

        let mut idx = 0;
        let mut do_loop = true;

        while do_loop {
            let mut end = idx + n;
            if end > self.length {
                end = self.length;
                do_loop = false;
            }

            let substring = &self.unreadable[idx .. end];
            if !substring.is_empty() && substring.len() == n {
                result.push(&self.unreadable[idx .. end]);
            }

            idx = end;
        }   

        result.sort_by_key( | &s | s.matches('?').count() );

        result.first().unwrap()

    }

    fn print(&self, pattern: &'a str) -> Option<(usize, String)> {

        let mut pattern_comparable = pattern.to_owned();
        let mut tmp = [0u8; 4];

        let pattern_length = pattern.len();

        for idx in 0 .. self.length {

            let pattern_idx = idx.rem_euclid(pattern_length);

            let pattern_char: char = pattern_comparable.chars().nth(pattern_idx)?;
            let barcode_char: char = self.unreadable.chars().nth(idx)?;

            if pattern_char != barcode_char && barcode_char != '?' {
                if pattern_char == '?' {
                    pattern_comparable.replace_range(pattern_idx .. pattern_idx + 1, barcode_char.encode_utf8(&mut tmp));
                } else {
                    return None;
                }
            }
        }

        Some((pattern_length, pattern_comparable))
    }

}

impl Default for Day4 {
    fn default() -> Self { Day4 }
}

impl Day4 {
    fn search_for_pattern(&self, barcode: Barcode) -> usize {

        let mut result = 0;

        for test_barcode_length in 1 .. barcode.length + 1 {
            let most_restrictive_pattern: &str = barcode.split(test_barcode_length);
            
            if let Some((nb_chars, _)) = barcode.print(most_restrictive_pattern) {
                result = nb_chars;
                break;
            }
        }

        result
    }
}

impl Challenge for Day4 {
    
    fn solve(&mut self, input: &str) -> Result<(String, String), Error> {
        
        let barcodes: Vec<Barcode> = input.split('\n').map( | s | Barcode::from_str(s.trim()) ).collect();

        let single_input_str = &input.replace('\n', "");
        let one_single_giant_barcode = Barcode::from_str(single_input_str);

        let mut result1 = 0;
        let result2: usize;

        for barcode in barcodes {
            result1 += self.search_for_pattern(barcode);
        }

        result2 = self.search_for_pattern(one_single_giant_barcode);

        Ok((result1.to_string(), result2.to_string()))
    }
}