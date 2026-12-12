impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut aa = i32::MAX;
        let mut bb = i32::MAX;
        let mut cc = i32::MIN;
        let mut dd = i32::MIN;
        for &ee in &nums {
            if ee < aa {
                bb = aa;
                aa = ee;
            } else if ee < bb {
                bb = ee;
            }
            if ee > dd {
                cc = dd;
                dd = ee;
            } else if ee > cc {
                cc = ee;
            }
        }
        let ff = 100_000_i64;
        (aa as i64 * bb as i64 * ff)
            .max(cc as i64 * dd as i64 * ff)
            .max(-(aa as i64) * dd as i64 * ff)
    }
}
