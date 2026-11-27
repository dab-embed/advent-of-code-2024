use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    println!("Input file = {file_path}");

    let file = match File::open(file_path) {
        Ok (f) => f,
        Err(e) => panic!("Could not open file = {file_path}, error = {e}")
    };
    let reader = BufReader::new(file); // Or use io::stdin().lock() for stdin

    let mut reports: Vec<Vec<i32>> = Vec::new();

    for line in reader.lines() {
        let line = match line { Ok (l) => l, Err(e) => panic!("Could not read line, error = {e}")};
        let report: Vec<i32> = line.split_whitespace()
                                   .map(|s| match s.parse::<i32>() {
                                        Ok(m) => m,
                                        Err(e) => panic!("Improperly formatted string, error = {e}")}
                                   )
                                   .collect();
        
        reports.push(report);
    }

    let mut safe = 0;
    for report in reports.iter()
    {
        let inc = report.windows(2)
                .map(|w| w[1] > w[0])
                .all(|x| x);
        let dec = report.windows(2)
                .map(|w| w[1] < w[0])
                .all(|x| x);
        let bounded = report.windows(2)
                .map(|w| (w[1] - w[0]).abs() <= 3)
                .all(|x| x);

        safe += if (inc | dec) & bounded {1} else {0};
    }

    println!("safe reports = {safe}");
}