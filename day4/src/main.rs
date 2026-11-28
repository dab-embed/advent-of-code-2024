use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn grid_move(grid: &Vec<Vec<char>>, pos: (usize, usize), dir: (isize, isize), c: char) -> bool
{
    let h = grid.len();
    let w = grid[0].len();

    let dst_x = match pos.0.checked_add_signed(dir.0)
    {
        Some(x) => x,
        None => { return false }
    };
    if dst_x >= w { return false };
    let dst_y = match pos.1.checked_add_signed(dir.1)
    {
        Some(y) => y,
        None => { return false }
    };
    if dst_y >= h { return false };

    if grid[dst_y][dst_x] == c {return true; }
    false
}

fn grid_find(grid: &Vec<Vec<char>>, pos: (usize, usize)) -> Vec<(usize, usize, isize, isize)>
{
    let target = vec!['M', 'A', 'S'];
    let dirs = vec![(0,1), (1,1), (1,0), (1,-1), (0,-1), (-1,-1), (-1,0), (-1,1)];
    let mut matches: Vec<(usize, usize, isize, isize)> = Vec::new();

    if grid[pos.1][pos.0] == 'X'
    {
        for dir in dirs.iter()
        {
            //println!("match: pos={:?}, c=X", pos);
            let mut pos_cur = pos;
            let mut found = true;
            for c in target.iter()
            {
                if grid_move(grid, pos_cur, *dir, *c)
                {
                    //println!("match: pos={:?}, dir={:?}, c={}", pos_cur, *dir, c);
                    pos_cur.0 = pos_cur.0.checked_add_signed(dir.0).unwrap();
                    pos_cur.1 = pos_cur.1.checked_add_signed(dir.1).unwrap();
                } else {
                    found = false;
                    break;
                }
            }

            if found { matches.push((pos.0, pos.1, dir.0, dir.1)); }
        }
    }

    matches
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

    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in reader.lines()
    {
        let line = match line { Ok (l) => l, Err(e) => panic!("Could not read line, error = {e}")};
        let chars: Vec<char> = line.chars().collect();
        grid.push(chars);
    }
    
    let mut matches: Vec<(usize, usize, isize, isize)> = Vec::new();

     for (y, row) in grid.iter().enumerate()
     {
         for (x, col) in row.iter().enumerate()
         {
             //print!("{}", col);
             matches.append(&mut grid_find(&grid, (x,y)));
         }
         //print!("\n");
     }

     println!("matches = {}", matches.len());
     println!("matches = {matches:?}");
}