impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let aa = nums.len();
        let mut bb = 0;
        let mut cc = 0;
        let mut dd = 0;
        for ee in 0..aa {
            let ff = if ee > 0 { cc } else { 0 };
            let gg = if ee + 1 >= aa {
                0
            } else {
                if ee + 1 > dd {
                    dd = ee + 1;
                    while dd + 1 < aa && nums[dd + 1] >= nums[dd] {
                        dd += 1;
                    }
                }
                dd - ee
            };
            if ee > 0 && ee + 1 < aa && nums[ee - 1] > nums[ee + 1] {
                bb = bb.max(ff as i32 + 1).max(gg as i32 + 1);
            } else {
                bb = bb.max((ff + gg + 1) as i32);
            }
            cc = if ee == 0 {
                1
            } else if nums[ee] >= nums[ee - 1] {
                cc + 1
            } else {
                1
            };
            bb = bb.max(cc as i32);
        }
        bb
    }
}
