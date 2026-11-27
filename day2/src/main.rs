use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn valid_slope(slope: i32, dir: bool) -> bool
{
    let sign= slope > 0;
    slope != 0 && slope.abs() <= 3 && dir == sign
}

fn valid_report(report: &Vec<i32>) -> bool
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
    valid
}

fn attempt_report_fix(report: &Vec<i32>) -> bool
{
    for (i, _level) in report.iter().enumerate()
    {
        let mut report_copy = report.clone();
        report_copy.remove(i);

        if valid_report(&report_copy)
        {
            return true
        }
    }

    return false
}

fn safe_reports_p1(reports: &Vec<Vec<i32>>) -> i32
{
    let mut safe = 0;
    for report in reports.iter() 
    {
        safe += if valid_report(report) {1} else {0};
    }

    safe
}

fn safe_reports_p2(reports: &Vec<Vec<i32>>) -> i32
{
    let mut safe = 0;
    for report in reports.iter() 
    {
        if valid_report(report)
        {
            safe += 1;
        }
        else
        {
            safe += if attempt_report_fix(report) {1} else {0};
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