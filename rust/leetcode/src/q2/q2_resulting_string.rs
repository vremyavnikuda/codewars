impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut aa = s.into_bytes();
        let mut bb = 0;
        for cc in 0..aa.len() {
            let dd = aa[cc];
            if bb > 0 && matches!(aa[bb - 1].abs_diff(dd), 1 | 25) {
                bb -= 1;
            } else {
                aa[bb] = dd;
                bb += 1;
            }
        }
        aa.truncate(bb);
        String::from_utf8(aa).unwrap()
    }
}
