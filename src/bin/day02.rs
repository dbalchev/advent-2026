use std::io;
use advent_2026::dump;

fn main() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let char_seq = "roygbv".as_bytes();
    let char_priority = "rvbgyo".as_bytes();
    for line in stdin.lines() {
        let mut line = line?.into_bytes();
        dump!(String::from_utf8(line.clone())?);
        let out_a = calc_steps(char_seq, &line);
        line.sort_by_key(|c|char_priority.iter().position(|a|a ==c));
        let out_b = calc_steps(char_seq, &line);

        dump!(String::from_utf8(line.clone())?);
        println!("out_a = {}", out_a);
        println!("out_b = {}", out_b);
    }
    Ok(())
}

fn calc_steps(char_seq: &[u8], bline: &[u8]) -> usize {
    let mut current_index = 0;
    for &char in bline {
        current_index += 1;
        while char_seq[current_index % char_seq.len()] != char {
            current_index += 1;
        }
    }
    return current_index;
}