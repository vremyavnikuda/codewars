impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let aa = s.as_bytes();
        let mut bb = [-1_i32; 26];
        let mut cc = 0_i64;
        let mut dd = 0_i64;
        for ee in 0..aa.len() {
            let ff = (aa[ee] - b'a') as usize;
            cc += ee as i64 - bb[ff] as i64;
            dd += cc;
            bb[ff] = ee as i32;
        }
        dd
    }
}
