use std::io;
use advent_2026::dump;

fn main() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let char_seq = "roygbv".as_bytes();
    for line in stdin.lines() {
        let line = line?;
        let bline = line.as_bytes(); 
        dump!(line);
        let mut current_index = 0;
        for &char in bline {
            current_index += 1;
            while char_seq[current_index % char_seq.len()] != char {
                current_index += 1;
            }
        }
        let out_a = current_index;
        dump!(out_a);
        println!("out_a = {}", out_a);
    }
    Ok(())
}