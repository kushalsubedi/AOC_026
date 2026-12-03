use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut frequency_map: HashMap<String, u32> = HashMap::new();

    for line_result in reader.lines() {
        let line = line_result?;

        let count = frequency_map.entry(line).or_insert(0);
        *count += 1;
    }
    // Get top 3 frequencies                  

    let mut frequencies : Vec<(&String, &u32)> = frequency_map.iter().collect();
   
    // frequencies.sort_by(|a, b: &(&String, &u32)| b.1.cmp(a.1));

    // print least 3 frequencies

    frequencies.sort_by(|a, b| a.1.cmp(b.1));

    println!("Least 3 frequencies:");
    let mut values = Vec::new();    
    for (value, count) in frequencies.iter().take(3) {
        // convert value to i32 and push to values vector
        values.push(value.parse::<i32>().unwrap());

        println!("{}: {}", value, count);
    }
    let mut result = 1;
    for v in values.iter() {
        result *= v;
    }
    println!("Result: {}", result);

    Ok(())
}
