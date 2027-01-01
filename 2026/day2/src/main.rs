use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file_name = "sample.txt";
    let file = File::open(file_name);

    if file.is_err() {
        println!("File {file_name} does not exist.")
    } else {
        let reader = BufReader::new(file.unwrap());

        for result_line in reader.lines() {
            if let Ok(line) = result_line {
                println!("{line}");
            }
        }
    }
}
