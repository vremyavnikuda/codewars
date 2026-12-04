impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let aa = s.as_bytes();
        let bb = aa.len();
        if bb == 0 {
            return -1;
        }
        for cc in 0..bb / 2 + 1 {
            if aa[cc] == aa[bb - cc - 1] {
                return cc as i32;
            }
        }
        -1
    }
}
