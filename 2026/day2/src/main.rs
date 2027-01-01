use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

type Result<T> = std::result::Result<T, ()>;

fn main() -> Result<()> {
    let mut map: HashMap<char, i32> = HashMap::new();
    let mut pattern = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let file_name = "input.txt";
    let file = File::open(file_name).map_err(|err| println!("ERROR: {err}"))?;
    let mut input = String::new();
    let mut reader = BufReader::new(file);
    reader
        .read_to_string(&mut input)
        .map_err(|err| println!("ERROR: could not read to string {err}"))?;
    let mut walk = 0;
    let mut count = 0;
    let mut i = 0;

    for pc in &pattern {
        println!("pc: {pc}");
        map.insert(*pc, 0);
    }
    for ic in input.chars() {
        if ic == '\n' {
            continue;
        }
        map.entry(ic)
            .and_modify(|counter| *counter += 1)
            .or_insert(0);
    }

    let mut rev_pattern = pattern.clone().split_off(1);
    let r = pattern[0];
    rev_pattern.reverse();

    println!("{map:?}");
    println!("{r:?}");
    println!("{rev_pattern:?}");
    println!("pattern {pattern:?}");

    let mut count = map.get(&r).unwrap_or_else(|| &0).clone() * 6 - 5;

    let mut i = 1;
    // loop {
    //     if *map.get(&pattern[i]).unwrap() == 0 {
    //         count += 1;
    //         i += 1;
    //     } else {
    //         break;
    //     }
    // }

    for rpc in rev_pattern {
        for (k, v) in &map {
            if *k == rpc {
                if *v == 0 {
                    continue;
                } else {
                    count += *v * 6;
                }
            }
        }
    }

    println!("{count}");

    // for c in input.chars() {
    //     if c == '\n' {
    //         continue;
    //     }
    //
    //     loop {
    //         println!("c: {c}");
    //         println!("i: {i}");
    //         println!("walk: {walk}");
    //         println!("count: {count}");
    //         println!("pattern: {}", pattern[i]);
    //         if c == pattern[i] {
    //             if walk == 0 {
    //                 count += 6;
    //             } else {
    //                 count += walk;
    //                 walk = 0;
    //             }
    //             break;
    //         } else {
    //             walk += 1;
    //             if i == pattern.len() - 1 {
    //                 i = 0;
    //             } else {
    //                 i += 1;
    //             }
    //         }
    //     }
    // }

    // println!("{count}");
    Ok(())
}
