use std::fs::File;
use std::io::{BufReader, Read};
use std::collections::HashMap;

// comment arrange function for part 1

fn arrange_color(input: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut rearranged_string = String::new();
    // select r first and every repeatation of r, then select the longest 
    // distant color from r which is v, then select every v because from v to v is 6 , after 
    // v is over then select longest distant color from v which is b and every b cause b to b is 6 
    // from b select g and from g to g, then select y and y to y  and o 
    rearranged_string.push_str(&"r".repeat(*counts.get(&'r').unwrap_or(&0)));
    rearranged_string.push_str(&"v".repeat(*counts.get(&'v').unwrap_or(&0)));
    rearranged_string.push_str(&"b".repeat(*counts.get(&'b').unwrap_or(&0)));
    rearranged_string.push_str(&"g".repeat(*counts.get(&'g').unwrap_or(&0)));
    rearranged_string.push_str(&"y".repeat(*counts.get(&'y').unwrap_or(&0)));
    rearranged_string.push_str(&"o".repeat(*counts.get(&'o').unwrap_or(&0)));

    return rearranged_string
}
fn main() {
    let file = File::open("input.txt").unwrap();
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
        println!(
            "\n {} -> {} : {}",
            colors[current],
            instruction,
            distance
        );

        total_distance += distance;
        current = target;
    }

    println!("Total distance: {}", total_distance);
}