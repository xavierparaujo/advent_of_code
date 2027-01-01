use advent_of_code::read_input;

fn valid_id(num: &i64) -> bool {
    let s = num.to_string();
    let len = s.len();

    if len % 2 != 0 {
        return true;
    }

    let (front, back) = s.split_at(len / 2);
    front != back
}

fn is_repeatable(num: &i64) -> bool {
    let s = num.to_string();
    let doubled = format!("{}{}", s, s);
    let range = &doubled[1..doubled.len() - 1];
    range.contains(&s)
}

fn main() {
    let result: i64 = read_input("day2", ",")
        .unwrap()
        .iter()
        .map(|s| s.trim())
        .map(|s| s.split_once("-").unwrap())
        .flat_map(|(start, end)| start.parse::<i64>().unwrap()..end.parse::<i64>().unwrap())
        .filter(|num| is_repeatable(num))
        .sum();

    println!("{result}")
}
