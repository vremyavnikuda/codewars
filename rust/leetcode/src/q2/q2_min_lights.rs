impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let mut aa = lights;
        let mut bb = 0_i32;
        for cc in 0..aa.len() {
            let dd = aa[cc];
            if dd > 0 {
                bb = bb.max(dd + 1);
            }
            if bb > 0 {
                if dd == 0 {
                    aa[cc] = -1;
                }
                bb -= 1;
            }
        }
        bb = 0;
        for cc in (0..aa.len()).rev() {
            let dd = aa[cc];
            if dd > 0 {
                bb = bb.max(dd + 1);
            }
            if bb > 0 {
                if dd == 0 {
                    aa[cc] = -1;
                }
                bb -= 1;
            }
        }
        let mut ee = 0_i32;
        let mut ff = 0_i32;
        for gg in aa {
            if gg == 0 {
                ff += 1;
            } else {
                ee += (ff + 2) / 3;
                ff = 0;
            }
        }
        ee += (ff + 2) / 3;
        ee
    }
}
