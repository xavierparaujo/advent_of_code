use std::error::Error;
use std::fs;

pub fn read_input(path: &str, split_char: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let mut result = Vec::new();
    for line in fs::read_to_string("src/bin/".to_string() + path + "/input.txt")
        .unwrap()
        .split(split_char)
    {
        let str_line = line.to_string();
        if str_line != "" {
            result.push(str_line);
        }
    }
    return Ok(result);
}

