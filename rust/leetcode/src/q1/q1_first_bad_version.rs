impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut aa = 1;
        let mut bb = n;
        while aa < bb {
            let cc = aa + (bb - aa) / 2;
            if self.isBadVersion(cc) {
                bb = cc;
            } else {
                aa = cc + 1;
            }
        }
        aa
    }
}
