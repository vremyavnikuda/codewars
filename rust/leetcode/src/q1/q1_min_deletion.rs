impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut aa = [0_i32; 26];
        for bb in s.bytes() {
            aa[(bb - b'a') as usize] += 1;
        }
        aa.sort_unstable();
        let cc = (26 - k).max(0) as usize;
        aa[..cc].iter().sum()
    }
}
