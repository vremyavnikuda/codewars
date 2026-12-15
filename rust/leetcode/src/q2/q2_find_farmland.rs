impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let aa = land.len();
        let bb = land[0].len();
        let mut cc = Vec::new();
        for dd in 0..aa {
            for ee in 0..bb {
                if land[dd][ee] == 0
                    || (ee > 0 && land[dd][ee - 1] == 1)
                    || (dd > 0 && land[dd - 1][ee] == 1)
                {
                    continue;
                }
                let mut ff = dd;
                while ff + 1 < aa && land[ff + 1][ee] == 1 {
                    ff += 1;
                }
                let mut gg = ee;
                while gg + 1 < bb && land[ff][gg + 1] == 1 {
                    gg += 1;
                }
                cc.push(vec![dd as i32, ee as i32, ff as i32, gg as i32]);
            }
        }
        cc
    }
}
