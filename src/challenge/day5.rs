use regex::{Regex, RegexSet};
use std::{fmt::{Display, Formatter, Result as FmtResult}, sync::{OnceLock}};
use threadpool::ThreadPool;
use std::sync::mpsc::{channel, Sender};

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

#[derive(Debug, Clone)]
struct Node{
    button: &'static Button,
    children: Vec<Node>
}

pub(crate) struct Day5;

#[derive(Debug, Clone)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
    Root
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

impl Node{
    fn resolve_new(&self, lhs: usize) -> usize {
        match self.button {
            Button::Number(rhs) => if lhs == 0 { *rhs } else { format!("{}{}", lhs, *rhs).parse().unwrap() }
            Button::Multiply(rhs) => lhs * rhs,
            Button::Divide(rhs) => lhs / rhs,
            Button::Replace(rhs_prev, rhs_succ) => lhs.to_string().replace(&rhs_prev.to_string(), &rhs_succ.to_string()).parse().unwrap(),
            Button::Oct => format!("{lhs:o}").parse().unwrap(),
            Button::Bksp => if lhs > 10 { let lhs_str = lhs.to_string(); lhs_str[0 .. lhs_str.len() -1].parse().unwrap() } else { 0 },
            _ => lhs
        }
    }
}

impl Day5 {
    fn build_tree(&self, parent_button: &'static Button, depth: usize, idx: usize) -> Node {
        if idx == depth {
            return Node {
                button: parent_button,
                children: Vec::new(),
            };
        }

        Node {
            button: &parent_button,
            children: AVAILABLE_BUTTONS.get().unwrap().iter().map( | b | self.build_tree(b, depth, idx + 1) ).collect(),
        }
    }

    fn sort_n_dedup(&self, vector: &mut Vec<usize>) {
        vector.sort();
        vector.dedup();
    }
}

impl Default for Day5 {
    fn default() -> Self { Day5 }
}

fn tree_traverse(pool: &ThreadPool, tx: &Sender<Vec<usize>>, root: &Node, lhs: usize) {

    let worker_pool = pool.clone();
    let worker_tx = tx.clone();

    let worker_root = root.clone();

    pool.execute(move || {
        let mut result: Vec<usize> = Vec::new();
        let value = worker_root.resolve_new(lhs);
        result.push(value);

        worker_root.children.iter().for_each(| n | { 
            tree_traverse(&worker_pool, &worker_tx, n, value);
        });

        worker_tx.send(result).unwrap();
    });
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

        // Create and define the thread pool
        let nb_workers = 32;
        let pool = ThreadPool::new(nb_workers);
        let (tx, rx) = channel();

        // Build the tree for task 1 in a recursive fashion
        let root1 = self.build_tree(&Button::Root, 3, 0);

        // Traverse the tree and collect the results from the rx Receiver
        tree_traverse(&pool, &tx, &root1, 0);
        drop(tx);
        let mut values1: Vec<usize> = rx.into_iter().collect::<Vec<Vec<usize>>>().concat();

        // Sort and deduplicate the result values
        self.sort_n_dedup(&mut values1);

        // result for challenge 1
        let result1:usize = values1.iter().sum();

        let (tx, rx) = channel();
        // Build the tree for challenge 2 
        let root2 = self.build_tree(&Button::Root, 10, 0);

        tree_traverse(&pool, &tx, &root2, 0);

        let values2: Vec<usize> = rx.into_iter().collect::<Vec<Vec<usize>>>().concat();

        dbg!(values2);
        Ok((result1.to_string(), String::new()))
    }
}