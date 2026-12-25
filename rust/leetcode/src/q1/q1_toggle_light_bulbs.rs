impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut aa = bulbs;
        let mut bb = aa.iter().fold(0_u128, |cc, &dd| cc ^ (1_u128 << dd));
        aa.clear();
        while bb != 0 {
            aa.push(bb.trailing_zeros() as i32);
            bb &= bb - 1;
        }
        aa
    }
}
