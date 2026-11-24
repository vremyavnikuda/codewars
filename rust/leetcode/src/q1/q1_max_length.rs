fn asd(mut aa: i64, mut bb: i64) -> i64 {
    while bb != 0 {
        let cc = aa % bb;
        aa = bb;
        bb = cc;
    }
    aa.abs()
}

impl Solution {
    pub fn max_length(nums: Vec<i32>) -> i32 {
        let aa = nums.iter().fold(0i64, |dd, &ee| dd.max(ee as i64));
        let bb = nums
            .iter()
            .fold(1i64, |dd, &ee| dd / asd(dd, ee as i64) * ee as i64);
        let cc = aa * bb;
        let dd = nums.len();
        let mut ee = 0i32;
        for ff in 0..dd {
            let (mut gg, mut hh, mut ii) = (1i64, 0i64, 1i64);
            for jj in ff..dd {
                let kk = nums[jj] as i64;
                gg *= kk;
                hh = asd(hh, kk);
                ii = ii / asd(ii, kk) * kk;
                if gg == hh * ii {
                    ee = ee.max((jj - ff + 1) as i32);
                }
                if gg > cc {
                    break;
                }
            }
        }
        ee
    }
}
