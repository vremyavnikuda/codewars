impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let asd = |aa: &mut Vec<usize>, mut cc: usize| {
            while aa[cc] != cc {
                aa[cc] = aa[aa[cc]];
                cc = aa[cc];
            }
            cc
        };
        let mut aa: Vec<usize> = (0..n as usize).collect();
        let mut bb = Vec::with_capacity(requests.len());
        for dd in &requests {
            let ee = asd(&mut aa, dd[0] as usize);
            let ff = asd(&mut aa, dd[1] as usize);
            let gg = ee == ff
                || restrictions.iter().all(|hh| {
                    let ii = asd(&mut aa, hh[0] as usize);
                    let jj = asd(&mut aa, hh[1] as usize);
                    !((ee == ii && ff == jj) || (ee == jj && ff == ii))
                });
            bb.push(gg);
            if gg && ee != ff {
                aa[ee] = ff;
            }
        }
        bb
    }
}
