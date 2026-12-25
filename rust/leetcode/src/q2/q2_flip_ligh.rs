impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let aa = n.min(6) as u32;
        let bb = [0b111111_u32, 0b010101, 0b101010, 0b100100];
        let mut cc = [false; 64];
        let mut dd = 0;
        for ee in 0..(1_u32 << 4) {
            let ff = ee.count_ones() as i32;
            if ff > presses || ff % 2 != presses % 2 {
                continue;
            }
            let mut gg = 0_u32;
            for hh in 0..4 {
                if (ee >> hh) & 1 == 1 {
                    gg ^= bb[hh];
                }
            }
            gg &= (1 << 6) - 1;
            gg >>= 6 - aa;
            let ii = gg as usize;
            if !cc[ii] {
                cc[ii] = true;
                dd += 1;
            }
        }
        dd
    }
}
