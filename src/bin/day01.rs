use anyhow;
use std::io;
use std::cmp;
use std::collections::HashMap;


fn main() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let mut inputs = vec![];
    for line in stdin.lines() {
        inputs.push((line?).parse::<i64>()?);
    }
    println!("inputs = {:?}", inputs);
    let mut counts = HashMap::<i64, i64>::new();
    for input in &inputs {
        *counts.entry(*input).or_insert(0) += 1;
    }
    println!("counts = {:?}", counts);
    let mut pairs : Vec<_> = counts.into_iter().collect();
    pairs.sort_by_key(|a| cmp::Reverse(a.1));
    println!("pairs = {:?}", pairs);

    let out_a = pairs[0].0 * pairs[1].0 * pairs[2].0;
    println!("out_a = {}", out_a);
    pairs.reverse();
    let out_b = pairs[0].0 * pairs[1].0 * pairs[2].0;
    println!("out_b = {}", out_b);

    Ok(())
}