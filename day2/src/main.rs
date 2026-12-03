use std::fs::File;
use std::io::{BufReader, Read};
use std::collections::HashMap;

fn arrange_color(input: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut rearranged_string = String::new();
    for color in colors {
        if let Some(count) = counts.get(&color) {
            for _ in 0..*count {
                rearranged_string.push(color);
            }
        }
    }
    return rearranged_string;

}
fn main() {
    let file = File::open("example.txt").unwrap();
    let mut reader = BufReader::new(file);

    let mut input = String::new();
    reader.read_to_string(&mut input).unwrap();
    let arranged_input = arrange_color(&input);
    print!("Arranged input: {}", arranged_input);

    let colors: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut current: usize = 0;
    let mut total_distance: usize = 0;

    for instruction in arranged_input.trim().chars() {
        let target = colors.iter().position(|&c| c == instruction).unwrap();

        let distance = (target + 6 - current) % 6;
        let distance = if distance == 0 { 6 } else { distance };

        total_distance += distance;
        current = target;
    }

    println!("Total distance: {}", total_distance);
}