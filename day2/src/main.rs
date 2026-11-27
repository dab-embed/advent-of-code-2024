use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn valid_slope(slope: i32, dir: bool) -> bool
{
    let sign= slope > 0;
    slope != 0 && slope.abs() <= 3 && dir == sign
}

fn safe_reports_p1(reports: &Vec<Vec<i32>>) -> i32
{
    let mut safe = 0;
    for report in reports.iter() 
    {
        let mut valid = true;
        let slopes: Vec<i32> = report.windows(2)
                .map(|w| w[1] - w[0])
                .collect();

        let dir = slopes[0] > 0;
        for slope in slopes.iter()
        {
            valid &= valid_slope(*slope, dir);
        }

        safe += if valid {1} else {0};
    }

    safe
}

fn safe_reports_p2(reports: &Vec<Vec<i32>>) -> i32
{
    let mut safe = 0;
    for report in reports.iter() 
    {
        let mut valid = true;
        let mut filter_applied = false;
        let mut slopes: Vec<i32> = report.windows(2)
                .map(|w| w[1] - w[0])
                .collect();
        let mut processed = 0;

        let total: i32 = slopes.iter().copied().sum();
        let dir = total > 0;

        while slopes.len() > 0
        {
            processed += 1;

            let mut slope = slopes.remove(0);
            if !valid_slope(slope, dir)
            {
                println!("slope={slope},dir={dir},total={total}");
                if !filter_applied
                {
                    filter_applied = true;
                    processed -= 1;
                    if slopes.len() > 0 && processed != 0
                    {
                        slope += slopes.remove(0);
                        valid &= valid_slope(slope, dir);
                    }
                }
                else { valid = false; }
            }
        }

        safe += if valid {1} else {0};
        let slopes: Vec<i32> = report.windows(2)
                .map(|w| w[1] - w[0])
                .collect();
        let max_abs = slopes.iter().map(|x| x.abs());
        if !valid && max_abs.max().unwrap() <= 3 {
            println!("invalid, slopes={slopes:?}, report={report:?}");
        }
    }
    safe
}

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

    let safe_p1 = safe_reports_p1(&reports);
    println!("safe reports (part 1) = {safe_p1}");

    let safe_p2 = safe_reports_p2(&reports);
    println!("safe reports (part 2) = {safe_p2}");
}