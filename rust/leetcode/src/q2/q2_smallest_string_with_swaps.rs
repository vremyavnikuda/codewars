impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        fn q1(q2: &mut [usize], mut q3: usize) -> usize {
            while q2[q3] != q3 {
                q2[q3] = q2[q2[q3]];
                q3 = q2[q3];
            }
            q3
        }
        let aa = s.len();
        let mut bb: Vec<usize> = (0..aa).collect();
        for cc in &pairs {
            let dd = q1(&mut bb, cc[0] as usize);
            let ee = q1(&mut bb, cc[1] as usize);
            bb[dd] = ee;
        }
        let mut ff: Vec<(usize, u8)> =
            s.bytes().enumerate().map(|(gg, hh)| (q1(&mut bb, gg), hh)).collect();
        ff.sort_unstable();
        let mut gg: Vec<usize> = (0..aa).collect();
        gg.sort_unstable_by_key(|&hh| (q1(&mut bb, hh), hh));
        let mut hh = s.into_bytes();
        for (&ii, jj) in gg.iter().zip(ff) {
            hh[ii] = jj.1;
        }
        String::from_utf8(hh).unwrap()
    }
}
