use std::{
    cmp::Reverse,
    collections::HashMap,
    convert::identity,
    io::BufRead,
};

use itertools::Itertools;

fn solve<T: Ord, F: Fn(usize) -> T>(input: Box<dyn BufRead>, f: F) -> String {
    let mut crates = input
        .lines()
        .map(|s| s.unwrap().parse::<i64>().unwrap())
        .fold(HashMap::new(), |mut crates, crate_id| {
            *crates.entry(crate_id).or_default() += 1;
            crates
        })
        .into_iter()
        .collect::<Vec<_>>();
    crates.sort_by_key(|&(_, amount)| f(amount));
    let solution = crates
        .into_iter()
        .map(|(id, _)| id)
        .chunks(3)
        .into_iter()
        .next()
        .unwrap()
        .product::<i64>();
    format!("{}", solution)
}

pub fn part_1(input: Box<dyn BufRead>) -> String {
    solve(input, Reverse)
}

pub fn part_2(input: Box<dyn BufRead>) -> String {
    solve(input, identity)
}
