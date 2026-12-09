impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut aa = [[false; 128]; 128];
        for bb in &mappings {
            aa[bb[0] as usize][bb[1] as usize] = true;
        }
        let ss = s.as_bytes();
        let tt = sub.as_bytes();
        let dd = tt.len();
        if dd > ss.len() {
            return false;
        }
        ss.windows(dd).any(|jj| {
            jj.iter().zip(tt).all(|(&hh, &ii)| {
                hh == ii || aa[ii as usize][hh as usize]
            })
        })
    }
}
