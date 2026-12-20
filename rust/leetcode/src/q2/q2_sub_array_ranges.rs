impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut aa = [0_i64; 1000];
        let mut bb = [0_i64; 1000];
        let mut cc = 0usize;
        let mut dd = 0_i64;
        let mut ee = 0_i64;
        for ff in 0..nums.len() {
            let gg = nums[ff] as i64;
            let mut hh = 1_i64;
            while cc > 0 && aa[cc - 1] >= gg {
                cc -= 1;
                dd -= aa[cc] * bb[cc];
                hh += bb[cc];
            }
            aa[cc] = gg;
            bb[cc] = hh;
            cc += 1;
            dd += gg * hh;
            ee += dd;
        }
        cc = 0;
        dd = 0;
        let mut ii = 0_i64;
        for ff in 0..nums.len() {
            let gg = nums[ff] as i64;
            let mut hh = 1_i64;
            while cc > 0 && aa[cc - 1] <= gg {
                cc -= 1;
                dd -= aa[cc] * bb[cc];
                hh += bb[cc];
            }
            aa[cc] = gg;
            bb[cc] = hh;
            cc += 1;
            dd += gg * hh;
            ii += dd;
        }
        ii - ee
    }
}
