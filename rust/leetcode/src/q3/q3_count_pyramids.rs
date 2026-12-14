impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let mut aa = grid;
        let bb = aa.len();
        let cc = aa[0].len();
        let mut dd = 0;
        for ee in (0..bb).rev() {
            for ff in 0..cc {
                if aa[ee][ff] == 0 {
                    aa[ee][ff] = -1;
                } else if ee == bb - 1 || ff == 0 || ff == cc - 1 {
                    aa[ee][ff] = 0;
                } else {
                    let gg = aa[ee + 1][ff - 1]
                        .min(aa[ee + 1][ff])
                        .min(aa[ee + 1][ff + 1])
                        + 1;
                    aa[ee][ff] = gg;
                    dd += gg;
                }
            }
        }
        for ee in 0..bb {
            for ff in 0..cc {
                if aa[ee][ff] == -1 {
                    continue;
                }
                if ee == 0 || ff == 0 || ff == cc - 1 {
                    aa[ee][ff] = 0;
                } else {
                    let gg = aa[ee - 1][ff - 1]
                        .min(aa[ee - 1][ff])
                        .min(aa[ee - 1][ff + 1])
                        + 1;
                    aa[ee][ff] = gg;
                    dd += gg;
                }
            }
        }
        dd
    }
}
