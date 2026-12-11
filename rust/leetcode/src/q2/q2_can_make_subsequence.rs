impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let aa = s.as_bytes();
        let bb = t.as_bytes();
        let cc = aa.len();
        let dd = bb.len();
        let mut ee = 0;
        let mut ff = 0;
        let mut gg = 0;
        while ff < cc && gg < dd {
            if aa[ff] == bb[gg] {
                ff += 1;
            }
            ff = ff.max(ee + 1);
            if aa[ee] == bb[gg] {
                ee += 1;
            }
            gg += 1;
        }
        ff == cc
    }
}
