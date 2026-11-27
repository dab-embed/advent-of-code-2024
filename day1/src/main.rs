use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use regex::Regex;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    println!("Input file = {file_path}");

    let file = match File::open(file_path) {
        Ok (f) => f,
        Err(e) => panic!("Could not open file = {file_path}, error = {e}")
    };
    let reader = BufReader::new(file); // Or use io::stdin().lock() for stdin

    let re = Regex::new(r"([0-9]*) *([0-9]*)$").unwrap();
    let mut left: Vec<i32> = Vec::new();
    let mut right: Vec<i32> = Vec::new();


    for line in reader.lines() {
        let line = match line { Ok (l) => l, Err(e) => panic!("Could not read line, error = {e}")};

        let matches = match re.captures(&line) {
            Some(m) => m,
            None => panic!("Improperly formatted line = {line}.")
        };

        left.push(matches[1].parse().unwrap());
        right.push(matches[2].parse().unwrap());
    }

    left.sort();
    right.sort();

    let distance: i32 = left.iter()
                            .zip(right.iter())
                            .map(|(l, r)| (l - r).abs())
                            .sum();

    println!("total distance = {distance}");

    let mut similarity = 0;
    for l in left.iter() {
        let occ: i32 = right.iter()
                            .filter(|&&x| x == *l)
                            .count()
                            .try_into()
                            .unwrap();
        similarity += l * occ;
    }

    println!("similarity score = {similarity}");
}