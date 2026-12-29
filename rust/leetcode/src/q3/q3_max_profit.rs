impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let mut aa = [0_u32; 22];
        for bb in &edges {
            aa[bb[1] as usize] |= 1_u32 << bb[0];
        }
        let cc = 1_usize << n;
        let mut dd = vec![-1_i32; cc];
        dd[0] = 0;
        for ee in 0..cc {
            let ff = dd[ee];
            if ff == -1 {
                continue;
            }
            let gg = ee.count_ones() as i32 + 1;
            let mut hh = (cc - 1) ^ ee;
            while hh != 0 {
                let ii = hh.trailing_zeros() as usize;
                hh &= hh - 1;
                let jj = aa[ii] as usize;
                if ee & jj == jj {
                    let kk = ee | (1 << ii);
                    let ll = ff + score[ii] * gg;
                    if ll > dd[kk] {
                        dd[kk] = ll;
                    }
                }
            }
        }
        dd[cc - 1]
    }
}
