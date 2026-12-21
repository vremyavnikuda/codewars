impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let aa = s1.as_bytes();
        let bb = s2.as_bytes();
        let cc = aa.len();
        let dd = bb.len();
        let mut ee = 0_i32;
        for ff in 0..2 {
            let gg = if ff == 0 { aa } else { bb };
            let mut hh = 0_i32;
            for &ii in gg {
                if ii.is_ascii_digit() {
                    hh = hh * 10 + (ii - b'0') as i32;
                    if hh > ee {
                        ee = hh;
                    }
                } else {
                    hh = 0;
                }
            }
        }
        let ff = (2 * ee) as usize + 1;
        let gg = (ff + 63) >> 6;
        let hh = (dd + 1) * gg;
        let mut ii = vec![0_u64; (cc + 1) * hh];
        let jj = ee as usize;
        ii[jj >> 6] |= 1_u64 << (jj & 63);
        for ll in 0..=cc {
            for mm in 0..=dd {
                let nn = ll * hh + mm * gg;
                if ll == cc && mm == dd {
                    return (ii[nn + (jj >> 6)] >> (jj & 63)) & 1 == 1;
                }
                for oo in 0..gg {
                    let mut pp = ii[nn + oo];
                    while pp != 0 {
                        let qq = (oo << 6) + pp.trailing_zeros() as usize;
                        pp &= pp - 1;
                        let rr = qq as i32 - ee;
                        let mut ss = 0_i32;
                        if rr <= 0 {
                            let tt = (ll + 3).min(cc);
                            for uu in ll..tt {
                                let vv = aa[uu];
                                if vv.is_ascii_digit() {
                                    ss = ss * 10 + (vv - b'0') as i32;
                                    let ww = nn + (uu + 1 - ll) * hh;
                                    let xx = (rr + ss + ee) as usize;
                                    ii[ww + (xx >> 6)] |= 1_u64 << (xx & 63);
                                } else {
                                    break;
                                }
                            }
                        }
                        ss = 0;
                        if rr >= 0 {
                            let tt = (mm + 3).min(dd);
                            for uu in mm..tt {
                                let vv = bb[uu];
                                if vv.is_ascii_digit() {
                                    ss = ss * 10 + (vv - b'0') as i32;
                                    let ww = nn + (uu + 1 - mm) * gg;
                                    let xx = (rr - ss + ee) as usize;
                                    ii[ww + (xx >> 6)] |= 1_u64 << (xx & 63);
                                } else {
                                    break;
                                }
                            }
                        }
                        if ll < cc && rr < 0 && !aa[ll].is_ascii_digit() {
                            let ww = nn + hh;
                            let xx = (rr + 1 + ee) as usize;
                            ii[ww + (xx >> 6)] |= 1_u64 << (xx & 63);
                        }
                        if mm < dd && rr > 0 && !bb[mm].is_ascii_digit() {
                            let ww = nn + gg;
                            let xx = (rr - 1 + ee) as usize;
                            ii[ww + (xx >> 6)] |= 1_u64 << (xx & 63);
                        }
                        if ll < cc && mm < dd && rr == 0 && aa[ll] == bb[mm] {
                            let ww = nn + hh + gg;
                            ii[ww + (jj >> 6)] |= 1_u64 << (jj & 63);
                        }
                    }
                }
            }
        }
        false
    }
}
