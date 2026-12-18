impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let aa = nums.len();
        let bb: i64 = nums.iter().map(|&mm| mm as i64).sum();
        let cc: i64 = cost.iter().map(|&nn| nn as i64).sum();
        let dd = k as i64;
        let mut ee = vec![0_i64; aa + 1];
        let mut ff = cc - cost[aa - 1] as i64;
        for gg in (0..aa).rev() {
            let mut hh = bb;
            let mut ii = cc;
            let mut jj = i64::MAX;
            for kk in (gg..aa).rev() {
                let ll = hh * (ii - ff) + dd * (cc - ff) + ee[kk + 1];
                jj = jj.min(ll);
                hh -= nums[kk] as i64;
                ii -= cost[kk] as i64;
            }
            ee[gg] = jj;
            if gg > 0 {
                ff -= cost[gg - 1] as i64;
            }
        }
        ee[0]
    }
}
