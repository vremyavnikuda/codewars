impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut aa = nums;
        let mut bb: std::collections::HashMap<i32, usize> =
            aa.iter().enumerate().map(|(cc, &dd)| (dd, cc)).collect();
        for ee in &operations {
            let (ff, gg) = (ee[0], ee[1]);
            let hh = bb[&ff];
            aa[hh] = gg;
            bb.insert(gg, hh);
        }
        aa
    }
}
