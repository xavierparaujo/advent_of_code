use advent_of_code::read_input;

fn main() {
    let input: Vec<String> = read_input("day1", "\n").unwrap();

    let mut pos = 50;
    let mut count = 0;
    for mut turn in input {
        println!("{:?}", turn);
        let mut dist = turn.split_off(1).parse::<i32>().unwrap();
        count += dist / 100;
        dist = dist % 100;

        if turn.chars().nth(0).unwrap() == 'R' {
            if dist >= 100 - pos {
                count += 1;
            }
            pos += dist;
            pos = pos % 100;
        } else {
            if (dist >= pos) && (pos != 0) {
                count += 1;
            }
            pos -= dist;
            pos = pos % 100;
        }
        if pos < 0 {
            pos += 100;
        }
    }
    println!("{:?}", count);
}
