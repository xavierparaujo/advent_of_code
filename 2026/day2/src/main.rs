use std::fs::File;
use std::io::{BufRead, BufReader};

type Result<T> = std::result::Result<T, ()>;

fn main() -> Result<()> {
    let pattern = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let file_name = "sample2.txt";
    let file = File::open(file_name).map_err(|err| println!("ERROR: {err}"))?;
    Ok(())
}
