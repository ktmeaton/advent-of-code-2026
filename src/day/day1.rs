use crate::{Part, read_to_vec};
use color_eyre::eyre::{Report, Result};
use log::info;
use std::collections::HashMap;

pub fn run(part: &Part) -> Result<usize, Report> {
    let lines = read_to_vec("data/day1.txt")?;
    let mut counts: HashMap<usize, usize> = HashMap::new();
    lines
        .into_iter().map(|s| s.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .for_each(|n| {counts.entry(n).and_modify(|n| *n += 1).or_insert(0); });
    let mut order = counts.iter().collect::<Vec<_>>();

    if *part == Part::One {
        order.sort_by(|a, b| { a.1.cmp(b.1).reverse() });
    } else {
        order.sort_by(|a, b| { a.1.cmp(b.1) });
    }
    let total = order[0..3].into_iter().map(|(n, _c)| *n).product();

    info!("total: {total}");
    Ok(total)
}

#[test]
fn part1() -> Result<(), Report> {
    let expected = 16309368;
    let observed = run(&Part::One)?;
    assert_eq!(observed, expected);
    Ok(())
}

#[test]
fn part2() -> Result<(), Report> {
    let expected = 60294190;
    let observed = run(&Part::Two)?;
    assert_eq!(observed, expected);
    Ok(())
}
