impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut aa = k;
        let mut bb = arr;
        let cc = bb.len();
        for dd in 0..cc {
            if bb.iter().filter(|ee| *ee == &bb[dd]).count() == 1 {
                aa -= 1;
                if aa == 0 {
                    return bb.swap_remove(dd);
                }
            }
        }
        String::new()
    }
}
