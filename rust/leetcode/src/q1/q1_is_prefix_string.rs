impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let aa = s.as_bytes();
        let mut bb = 0;
        for cc in &words {
            let dd = cc.as_bytes();
            if bb + dd.len() > aa.len() {
                return false;
            }
            if &aa[bb..bb + dd.len()] != dd {
                return false;
            }
            bb += dd.len();
            if bb == aa.len() {
                return true;
            }
        }
        false
    }
}
