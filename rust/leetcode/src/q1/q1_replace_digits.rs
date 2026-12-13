impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut aa = s.into_bytes();
        let bb = aa.len();
        for cc in (1..bb).step_by(2) {
            aa[cc] = aa[cc - 1] + aa[cc] - b'0';
        }
        String::from_utf8(aa).unwrap()
    }
}
