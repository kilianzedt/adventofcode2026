use regex::{Regex, RegexSet};
use std::{collections::HashSet, fmt::{Display, Formatter, Result as FmtResult}, sync::OnceLock};

use crate::challenge::{Challenge, error::Error};

const REGEX_PATTERNS: [&'static str; 6] = [
    r"\[(\d)\]",
    r"\[\*(\d)\]",
    r"\[/(\d)\]",
    r"\[(\d)->(\d)\]",
    r"\[oct\]",
    r"\[bksp\]",
];

static AVAILABLE_BUTTONS: OnceLock<Vec<Button>> = OnceLock::new();

pub(crate) struct Day5;

#[derive(Debug, Clone)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
    Root,
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let result = match self {
            Button::Number(x) => format!("{x}"),
            Button::Multiply(x) => format!("*{x}"),
            Button::Divide(x) => format!("/{x}"),
            Button::Replace(x, y) => format!("{x}->{y}"),
            Button::Oct => "[oct]".to_string(),
            Button::Bksp => "[bksp]".to_string(),
            Button::Root => "[root]".to_string(),
        };

        write!(f, "{result}")
    }
}

impl Day5 {

    fn build_tree_and_calculate(
        &self, 
        result: &mut HashSet<usize>, 
        button: &'static Button, 
        lhs: usize,
        depth: usize, 
        idx: usize
    ) {
        if depth > 0 && idx == depth {
            return;
        }

        let value = match button {
            Button::Number(rhs) => if lhs == 0 { *rhs } else { format!("{}{}", lhs, *rhs).parse().unwrap() }
            Button::Multiply(rhs) => lhs * rhs,
            Button::Divide(rhs) => lhs / rhs,
            Button::Replace(rhs_prev, rhs_succ) => lhs.to_string().replace(&rhs_prev.to_string(), &rhs_succ.to_string()).parse().unwrap(),
            Button::Oct => format!("{lhs:o}").parse().unwrap(),
            Button::Bksp => if lhs > 10 { let lhs_str = lhs.to_string(); lhs_str[0 .. lhs_str.len() -1].parse().unwrap() } else { 0 },
            _ => lhs
        };

        if value.to_string().len() > 4 {
            return;
        }

        let is_new = result.insert(value);

        if depth == 0 && !is_new {
            return;
        }

        AVAILABLE_BUTTONS.get().unwrap().iter().for_each(| child_button | self.build_tree_and_calculate(result, child_button, value, depth, idx + 1));
        
    }

}

impl Default for Day5 {
    fn default() -> Self { Day5 }
}

impl Challenge for Day5 {

    fn solve(&mut self, input: &str) -> Result<(String, String), Error> {

        // Compile regexes for identifying the button labels
        let regex_set = RegexSet::new(REGEX_PATTERNS).unwrap();
        let regexes: Vec<Regex> = regex_set
            .patterns()
            .iter()
            .map(|pat| Regex::new(pat).unwrap() )
            .collect();

        // Get all button labels from input and map them into the AVAILABLE_BUTTONS static
        let button_labels: Vec<&str> = input.split(' ').collect();
        let mut available_buttons: Vec<Button> = Vec::new();

        for button_label in button_labels {
            let regex_index: usize = *regex_set.matches(button_label).into_iter().collect::<Vec<_>>().first().unwrap();

            let chosen_regex = &regexes[regex_index];
            let captures = chosen_regex.captures(button_label).unwrap();

            available_buttons.push(match regex_index {
                0 => Button::Number(captures[1].parse().unwrap()),
                1 => Button::Multiply(captures[1].parse().unwrap()),
                2 => Button::Divide(captures[1].parse().unwrap()),
                3 => Button::Replace(captures[1].parse().unwrap(), captures[2].parse().unwrap()),
                4 => Button::Oct,
                5 => Button::Bksp,
                _ => return Err(Error::new("Pattern not matched!"))
            });
        }

        AVAILABLE_BUTTONS.set(available_buttons).unwrap();

        let mut values1: HashSet<usize> = HashSet::new();
        self.build_tree_and_calculate(&mut values1, &Button::Root, 0, 4, 0);
        let result1:usize = values1.iter().sum();

        dbg!(result1);

        let mut values2: HashSet<usize> = HashSet::new();
        self.build_tree_and_calculate(&mut values2, &Button::Root, 0, 0, 0);
        let result2: usize = values2.iter().sum();

        Ok((result1.to_string(), result2.to_string()))
    }
}