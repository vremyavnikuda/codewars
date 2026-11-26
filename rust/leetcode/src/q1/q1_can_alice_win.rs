impl Solution {
    pub fn can_alice_win(n: i32) -> bool {
        matches!(n, 10..=18 | 27..=33 | 40..=44 | 49..=51 | 54)
    }
}
