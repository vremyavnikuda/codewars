impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let aa = nums.len();
        let mut bb = 0_i64;
        let mut cc: i64 = nums.iter().map(|&dd| dd as i64).sum();
        let mut ee = 0;
        let mut ff = cc;
        for gg in 0..aa {
            bb += nums[gg] as i64;
            cc -= nums[gg] as i64;
            let hh = bb / (gg as i64 + 1);
            let ii = if gg + 1 == aa { 0 } else { cc / (aa - gg - 1) as i64 };
            let jj = (hh - ii).abs();
            if jj < ff {
                ee = gg as i32;
                ff = jj;
            }
        }
        ee
    }
}
