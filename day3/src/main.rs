use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(PartialEq, Debug)]

enum Op {
    OpDo = 0,
    OpDont,
    OpMul,
    OpNop
}

fn find_op(line: &str) -> (Op, usize)
{
    let mut found = false;
    let next_do = match line.find("do()")
    {
        Some(i) => {found = true; i + 4},
        None => { line.len() }
    };
    let next_dont = match line.find("don't()")
    {
        Some(i) => {found = true; i + 7},
        None => { line.len() }
    };
    let next_mul = match line.find("mul(")
    {
        Some(i) => {found = true; i + 4},
        None => { line.len() }
    };
    let mut ret = (Op::OpDo, next_do);
    if next_dont < ret.1 { ret = (Op::OpDont, next_dont); }
    if next_mul < ret.1 { ret = (Op::OpMul, next_mul); }
    if !found { ret = (Op::OpNop, 0); }
    ret
}

fn find_args(line: &str) -> (bool, i32, i32)
{
    let mut subline = line;
    let mut found = true;
    let middle=  match subline.find(",")
    {
        Some(i) => i + 1,
        None => { found = false; 0 }
    };
    subline = &subline[middle..];
    let end=  match subline.find(")")
    {
        Some(i) => middle + i,
        None => { found = false; 0 }
    };
    let x = &line[..middle-1];
    let y = &line[middle..end];
    let x = match x.parse::<i32>()
    {
        Ok(i) => i,
        Err(_e) => {found = false; 0}
    };
    let y = match y.parse::<i32>()
    {
        Ok(i) => i,
        Err(_e) => {found = false; 0}
    };
    //println!("found = {found}, mul({x},{y})");
    (found, x, y)
}

fn parse_ops(line: &str, enabled: &mut bool) -> Vec<(i32, i32)>
{
    let mut ops: Vec<(i32, i32)> = Vec::new();

    let mut index = 0;
    while index < line.len()
    {
        let (op, start) = find_op(&line[index..]);
        //println!("index={index}, op={op:?}, start={start}");
        index += start;

        match op
        {
            Op::OpNop => break,
            Op::OpDo => {*enabled = true},
            Op::OpDont => {*enabled = false},
            Op::OpMul => 
            {
                if *enabled
                {
                    let (found, x, y) = find_args(&line[index..]);
                    if found { ops.push((x,y)) };
                }
            }
        }

    }
    ops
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

    let mut ops: Vec<(i32, i32)> = Vec::new();

    let mut enabled = true;
    for line in reader.lines()
    {
        let line = match line { Ok (l) => l, Err(e) => panic!("Could not read line, error = {e}")};
        let mut new_ops = parse_ops(&line, &mut enabled);
        ops.append(&mut new_ops);
        let open_len = ops.len();
    }

    let mut sum = 0;
    for op in ops.iter()
    {
        sum += op.0 * op.1;
    }

    println!("sum = {sum}");
}