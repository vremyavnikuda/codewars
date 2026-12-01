use std::collections::HashMap;

fn counts(input: &str) -> Vec<(u64, u64)> {
    let mut m = HashMap::new();
    for x in input.split_whitespace().map(|s| s.parse::<u64>().unwrap()) {
        *m.entry(x).or_insert(0) += 1;
    }
    m.into_iter().collect()
}

pub fn solve(input: &str) -> u64 {
    let mut v = counts(input);
    v.sort_unstable_by(|x, y| y.1.cmp(&x.1));
    v.iter().take(3).map(|x| x.0).product()
}

pub fn solve2(input: &str) -> u64 {
    let mut v = counts(input);
    v.sort_unstable_by_key(|x| x.1);
    v.iter().take(3).map(|x| x.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "57 57 55 57 76 78 57 45 43 78 43 76 43 57 45 57 76 43 43 76";
        assert_eq!(solve(input), 186_276);
        assert_eq!(solve2(input), 193_050);
    }

    #[test]
    fn puzzle() {
        assert_eq!(solve(include_str!("input.txt")), 30_132_480);
        assert_eq!(solve2(include_str!("input.txt")), 13_971_330);
    }
}
