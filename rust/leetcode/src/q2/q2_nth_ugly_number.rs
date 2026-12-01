impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn q1(mut q2: i128, mut q3: i128) -> i128 {
            while q3 != 0 {
                (q2, q3) = (q3, q2 % q3);
            }
            q2
        }
        let (aa, bb, cc) = (a as i128, b as i128, c as i128);
        let dd = aa / q1(aa, bb) * bb;
        let ee = aa / q1(aa, cc) * cc;
        let ff = bb / q1(bb, cc) * cc;
        let gg = dd / q1(dd, cc) * cc;
        let hh = n as i128;
        let mut ii = 1;
        let mut jj = 2_000_000_000;
        while ii < jj {
            let kk = (ii + jj) >> 1;
            if kk / aa + kk / bb + kk / cc - kk / dd - kk / ee - kk / ff + kk / gg >= hh {
                jj = kk;
            } else {
                ii = kk + 1;
            }
        }
        ii as i32
    }
}
