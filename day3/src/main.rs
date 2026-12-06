use std::io::{BufReader, Read};
use std::fs::File;
use std::collections::HashSet;

fn count_square(positions: &Vec<[usize; 2]>) -> usize {
    let points: HashSet<(i32, i32)> = positions
        .iter()
        .map(|p| (p[0] as i32, p[1] as i32))
        .collect();

    let mut squares: HashSet<Vec<(i32, i32)>> = HashSet::new();

    for i in 0..positions.len() {
        for j in i + 1..positions.len() {
            let (r1, c1) = (positions[i][0] as i32, positions[i][1] as i32);
            let (r2, c2) = (positions[j][0] as i32, positions[j][1] as i32);

            let dr = r2 - r1;
            let dc = c2 - c1;

            // Ignore identical points
            if dr == 0 && dc == 0 {
                continue;
            }

            // Try both perpendicular directions
            for sign in [-1, 1] {
                let rr = -dc * sign;
                let rc = dr * sign;

                let p3 = (r1 + rr, c1 + rc);
                let p4 = (r2 + rr, c2 + rc);

                if points.contains(&p3) && points.contains(&p4) {
                    let mut square = vec![
                        (r1, c1),
                        (r2, c2),
                        p3,
                        p4,
                    ];

                    square.sort_unstable();
                    squares.insert(square);
                }
            }
        }
    }

    squares.len()
}





fn main() {

    let file = File::open("input.txt").unwrap();
    let mut reader = BufReader::new(file);
    // initialize a Buffer first, a buffer is a temporary storage area, it can be used to store data temporarily before it is processed or written to a file. In this case, we are using a buffer to read the contents of the file into memory before processing it.

    let mut input = String::new();
    // why do we need a mut input = String::new()? 
    // because we need to read the contents of the file into a string, 
    // and we need to be able to modify that string as we read the file. 
    // The String::new() function creates a new, empty string, 
    //and the mut keyword allows us to modify that string as we read the file.

    reader.read_to_string(&mut input).unwrap();
    // this line reads the contents of the file into the input string.
    // read character wise
    let mut positions: Vec<[usize; 2]> = Vec::new();

    for (r, line) in input.trim().lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                positions.push([r, c]);
            }
        }
    }
    let square_count = count_square(&positions);

    println!("{}",square_count);
  
}
 