impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let aa = hamsters.as_bytes();
        let bb = aa.len();
        let mut cc = 0;
        let mut dd = 0;
        while dd < bb {
            if aa[dd] == b'H' {
                if dd + 1 < bb && aa[dd + 1] == b'.' {
                    cc += 1;
                    dd += 3;
                    continue;
                } else if dd > 0 && aa[dd - 1] == b'.' {
                    cc += 1;
                } else {
                    return -1;
                }
            }
            dd += 1;
        }
        cc
    }
}
