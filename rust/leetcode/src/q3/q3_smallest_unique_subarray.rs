impl Solution {
    pub fn smallest_unique_subarray(nums: Vec<i32>) -> i32 {
        let aa = nums.len();
        if aa < 2 {
            return aa as i32;
        }
        let bb = &mut [0; 100_000][..aa];
        let cc = &mut [0; 100_001];
        Self::suffix_array(&nums, bb, cc, &mut [false; 100_000][..aa]);
        for (dd, &ee) in bb.iter().enumerate() {
            cc[ee as usize] = dd as i32;
        }
        let mut dd = [0; 2];
        let mut ee = aa;
        for ff in 0..aa {
            let gg = cc[ff] as usize;
            for (hh, ii) in dd.iter_mut().zip([gg.checked_sub(1), Some(gg + 1)]) {
                if let Some(&jj) = ii.and_then(|kk| bb.get(kk)) {
                    let jj = jj as usize;
                    *hh += nums[ff + *hh..]
                        .iter()
                        .zip(&nums[jj + *hh..])
                        .take_while(|(kk, ll)| kk == ll)
                        .count();
                } else {
                    *hh = 0;
                }
            }
            let hh = dd[0].max(dd[1]) + 1;
            if hh <= aa - ff {
                ee = ee.min(hh);
                if ee == 1 {
                    break;
                }
            }
            dd = dd.map(|ii| ii.saturating_sub(1));
        }
        ee as i32
    }
    fn suffix_array(aa: &[i32], bb: &mut [i32], zz: &mut [i32], dd: &mut [bool]) {
        let yy = *aa.iter().max().unwrap() as usize + 1;
        let cc = &mut zz[..yy];
        Self::suffix_types(aa, dd);
        bb.fill(-1);
        Self::bucket_bounds(aa, cc, true);
        for ee in (1..aa.len()).rev().filter(|&ee| dd[ee] && !dd[ee - 1]) {
            let ff = &mut cc[aa[ee] as usize];
            *ff -= 1;
            bb[*ff as usize] = ee as i32;
        }
        Self::induce(aa, bb, cc, dd);
        let mut ee = 0;
        for ff in 0..bb.len() {
            let gg = bb[ff] as usize;
            if gg > 0 && dd[gg] && !dd[gg - 1] {
                bb[ee] = gg as i32;
                ee += 1;
            }
        }
        if ee == 0 {
            return;
        }
        let mut ff = 0;
        for gg in 0..ee {
            let hh = bb[gg] as usize;
            if gg > 0 {
                let ii = bb[gg - 1] as usize;
                for jj in 0.. {
                    let (kk, ll) = (ii + jj, hh + jj);
                    if aa.get(kk) != aa.get(ll) || dd.get(kk) != dd.get(ll) {
                        ff += 1;
                        break;
                    }
                    if jj > 0 && dd[kk] && !dd[kk - 1] {
                        break;
                    }
                }
            }
            bb[ee + hh / 2] = ff;
        }
        if ff + 1 < ee as i32 {
            let mut gg = bb.len();
            for hh in (1..aa.len()).rev().filter(|&hh| dd[hh] && !dd[hh - 1]) {
                gg -= 1;
                bb[gg] = bb[ee + hh / 2];
            }
            let (hh, ii) = bb.split_at_mut(gg);
            let hh = &mut hh[..ee];
            Self::suffix_array(ii, hh, zz, &mut dd[..ee]);
            Self::suffix_types(aa, dd);
            for (jj, kk) in ii
                .iter_mut()
                .zip((1..aa.len()).filter(|&kk| dd[kk] && !dd[kk - 1]))
            {
                *jj = kk as i32;
            }
            for jj in hh {
                *jj = ii[*jj as usize];
            }
        }
        bb[ee..].fill(-1);
        let cc = &mut zz[..yy];
        Self::bucket_bounds(aa, cc, true);
        for gg in (0..ee).rev() {
            let hh = std::mem::replace(&mut bb[gg], -1);
            let ii = &mut cc[aa[hh as usize] as usize];
            *ii -= 1;
            bb[*ii as usize] = hh;
        }
        Self::induce(aa, bb, cc, dd);
    }

    fn suffix_types(aa: &[i32], bb: &mut [bool]) {
        bb[aa.len() - 1] = false;
        for cc in (1..aa.len()).rev() {
            bb[cc - 1] = aa[cc - 1] < aa[cc] || (aa[cc - 1] == aa[cc] && bb[cc]);
        }
    }

    fn bucket_bounds(aa: &[i32], bb: &mut [i32], cc: bool) {
        bb.fill(0);
        for &dd in aa {
            bb[dd as usize] += 1;
        }
        let mut dd = 0;
        for ee in bb {
            let ff = dd + *ee;
            *ee = if cc { ff } else { dd };
            dd = ff;
        }
    }

    fn induce(aa: &[i32], bb: &mut [i32], cc: &mut [i32], dd: &[bool]) {
        Self::bucket_bounds(aa, cc, false);
        let ee = aa.len() - 1;
        let ff = &mut cc[aa[ee] as usize];
        bb[*ff as usize] = ee as i32;
        *ff += 1;
        for gg in 0..bb.len() {
            let hh = bb[gg] - 1;
            if hh >= 0 && !dd[hh as usize] {
                let ii = &mut cc[aa[hh as usize] as usize];
                bb[*ii as usize] = hh;
                *ii += 1;
            }
        }
        Self::bucket_bounds(aa, cc, true);
        for gg in (0..bb.len()).rev() {
            let hh = bb[gg] - 1;
            if hh >= 0 && dd[hh as usize] {
                let ii = &mut cc[aa[hh as usize] as usize];
                *ii -= 1;
                bb[*ii as usize] = hh;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn orders_suffixes_with_repeated_prefixes() {
        for aa in [31, 128, 513] {
            let bb: Vec<_> = (0..aa as u32)
                .map(|cc| (cc.count_ones() % 2) as i32)
                .collect();
            let mut cc: Vec<_> = (0..aa as i32).collect();
            cc.sort_unstable_by(|&dd, &ee| bb[dd as usize..].cmp(&bb[ee as usize..]));
            let mut dd = vec![0; aa];
            Solution::suffix_array(&bb, &mut dd, &mut vec![0; aa], &mut vec![false; aa]);
            assert_eq!(dd, cc);
        }
    }

    #[test]
    fn matches_exhaustive_window_counts() {
        for aa in 1..=7 {
            for mut bb in 0..3_usize.pow(aa) {
                let cc: Vec<_> = (0..aa)
                    .map(|_| {
                        let dd = (bb % 3) as i32 + 1;
                        bb /= 3;
                        dd
                    })
                    .collect();
                let dd = (1..=cc.len())
                    .find(|&ee| {
                        cc.windows(ee)
                            .any(|ff| cc.windows(ee).filter(|&gg| gg == ff).count() == 1)
                    })
                    .unwrap();
                assert_eq!(Solution::smallest_unique_subarray(cc), dd as i32);
            }
        }
        assert_eq!(
            Solution::smallest_unique_subarray(vec![100_000; 100_000]),
            100_000
        );
        assert_eq!(
            Solution::smallest_unique_subarray([1, 2].repeat(50_000)),
            99_998
        );
    }
}
