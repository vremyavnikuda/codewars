impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let aa = nums.len();
        if aa <= 2 {
            return aa as i32;
        }
        let mut bb = 3;
        let mut cc = 1;
        let mut dd = 0;
        for ee in 0..aa {
            let ff = if ee == 0 {
                1
            } else if ee == 1 {
                2
            } else if nums[ee] - nums[ee - 1] == nums[ee - 1] - nums[ee - 2] {
                cc + 1
            } else {
                2
            };
            bb = bb.max(ff);
            if ee > 0 {
                bb = bb.max(cc + 1);
            }
            let gg = if ee + 1 >= aa {
                0
            } else {
                let hh = ee + 1;
                if hh >= dd {
                    dd = hh;
                    if dd + 1 < aa {
                        let ii = nums[dd + 1] - nums[dd];
                        while dd + 1 < aa && nums[dd + 1] - nums[dd] == ii {
                            dd += 1;
                        }
                    }
                }
                (dd - hh + 1) as i32
            };
            if ee + 1 < aa {
                bb = bb.max(gg + 1);
            }
            if ee > 0 && ee + 1 < aa {
                let ii = nums[ee + 1] - nums[ee - 1];
                if ii % 2 == 0 {
                    let ii = ii / 2;
                    let mut jj = 3;
                    if ee > 1 && ii == nums[ee - 1] - nums[ee - 2] {
                        jj += cc - 1;
                    }
                    if ee + 2 < aa && ii == nums[ee + 2] - nums[ee + 1] {
                        jj += gg - 1;
                    }
                    bb = bb.max(jj);
                }
            }
            cc = ff;
        }
        bb
    }
}
