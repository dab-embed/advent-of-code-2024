use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Clone, Copy, PartialEq, Debug, PartialOrd, Ord, Eq)]
struct Point {
    x: isize,
    y: isize    
}

#[derive(Clone, Copy, Debug)]
struct Slope {
    x: isize,
    y: isize    
}

#[derive(Clone, Copy, Debug)]
struct Segment {
    p: Point,
    m: Slope,
    d: isize
}

impl Segment 
{
    fn points(&self) -> Vec<Point>
    {
        let mut points: Vec<Point> = Vec::new();
        for t in 0..self.d
        {
            let p = Point{
                x: self.p.x + self.m.x*t,
                y: self.p.y + self.m.y*t };
            points.push(p);
        }
        points
    } 

    fn contains(&self, p: Point) -> bool
    {
        self.points().contains(&p)
    } 

    fn intersects(&self, s: Segment) -> Option<Point>
    {
        let points = s.points();
        for p in points.iter()
        {
            if self.contains(*p) { return Some(*p); }
        }
        None
    }

    fn diag(&self) -> bool
    {
        (self.m.x != 0) && (self.m.y != 0)
    }
}

fn grid_move(grid: &Vec<Vec<char>>, p: Point, m: Slope, c: char) -> bool
{
    let h = grid.len().try_into().unwrap();
    let w = grid[0].len().try_into().unwrap();

    let dst_x = p.x + m.x;
    if dst_x < 0 || dst_x >= w { return false; }

    let dst_y = p.y + m.y;
    if dst_y < 0 || dst_y >= h { return false; }

    let y: usize = dst_y.try_into().unwrap();
    let x: usize = dst_x.try_into().unwrap();
    if grid[y][x] == c { return true; }
    false
}

fn grid_find(grid: &Vec<Vec<char>>, p: Point, target: &Vec<char>) -> Vec<Segment>
{
    let dirs: Vec<Slope> = vec![
        Slope {x:0,y:1},
        Slope {x:1,y:1},
        Slope {x:1,y:0},
        Slope {x:1,y:-1},
        Slope {x:0,y:-1},
        Slope {x:-1,y:-1},
        Slope {x:-1,y:0},
        Slope {x:-1,y:1}];
    let mut matches: Vec<Segment> = Vec::new();

    let y: usize = p.y.try_into().unwrap();
    let x: usize = p.x.try_into().unwrap();
    if grid[y][x] == target[0]
    {
        let start = p;        
        for dir in dirs.iter()
        {
            let mut p_cur = p;
            let mut found = true;
            for c in target[1..].iter()
            {
                if grid_move(grid, p_cur, *dir, *c)
                {
                    p_cur.x = p_cur.x + dir.x;
                    p_cur.y = p_cur.y + dir.y;
                } else {
                    found = false;
                    break;
                }
            }

            let s = Segment
            {
                p: start,
                m: *dir,
                d: target.len().try_into().unwrap()
            };
            if found { matches.push(s); }
        }
    }

    matches
}

fn grid_find_matches(grid: &Vec<Vec<char>>, target: &Vec<char>) -> Vec<Segment>
{
    let mut matches: Vec<Segment> = Vec::new();

    for (y, row) in grid.iter().enumerate()
    {
        for (x, _col) in row.iter().enumerate()
        {
            let px = x.try_into().unwrap();
            let py = y.try_into().unwrap();
            matches.append(&mut grid_find(&grid, Point{x: px, y: py}, target));
        }
    }

    matches
}

fn find_intersections(grid: &Vec<Vec<char>>, lines: &Vec<Segment>, target: char) -> Vec<Point>
{
    let mut intersections: Vec<Point> = Vec::new();
    let mut segments = lines.clone();

    // Get all intersections
    while !segments.is_empty()
    {
        let s1 = segments.pop().unwrap();
        for s2 in segments.iter()
        {
            match s1.intersects(*s2)
            {
                Some(p) => { if s1.diag() && s2.diag() { intersections.push(p); } },
                None => {}
            }
        }
    }

    // Find only intersections on target char
    let mut filtered: Vec<Point> = Vec::new();
    for p in intersections.iter()
    {
        let h = grid.len().try_into().unwrap();
        let w = grid[0].len().try_into().unwrap();
        let y = p.y;
        let x = p.x;

        if x < 0 || x >= w { continue; }
        if y < 0 || y >= h { continue; }

        let y: usize = p.y.try_into().unwrap();
        let x: usize = p.x.try_into().unwrap();
        if grid[y][x] == target
        {
            println!("intersection @ {:?}", p);
            filtered.push(*p);
        }
    }

    filtered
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
    
    let target_p1: Vec<char> = vec!['X', 'M', 'A', 'S'];
    let matches_p1 = grid_find_matches(&grid, &target_p1);
     println!("matches (part 1) = {}", matches_p1.len());

    let target_p2: Vec<char> = vec!['M', 'A', 'S'];
    let matches_p2 = grid_find_matches(&grid, &target_p2);
     println!("matches (part 2) = {}", matches_p2.len());

    let intersections = find_intersections(&grid, &matches_p2, 'A');
    println!("intersections (part 2) = {}", intersections.len());
    println!("intersections (part 2) = {:?}", intersections);

    for row in grid.iter()
    {
        for col in row
        {
            print!("{col}");
        }
        print!("\n");
    }

    for (y, row) in grid.iter().enumerate()
    {
        for (x, col) in row.iter().enumerate()
        {
            let ix = x.try_into().unwrap();
            let iy = y.try_into().unwrap();
            let p = Point {x:ix, y:iy};
            if intersections.contains(&p) { print!("{col}"); }
            else { print!{"."} };
        }
        print!("\n");
    }
}