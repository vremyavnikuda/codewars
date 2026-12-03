impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        fn q1(q2: &[Vec<usize>], q3: &mut [i32], q4: &[usize]) -> Vec<usize> {
            let mut q5: Vec<usize> = q4.iter().copied().filter(|&q6| q3[q6] == 0).collect();
            let mut q6 = 0;
            while q6 < q5.len() {
                let q7 = q5[q6];
                q6 += 1;
                for &q8 in &q2[q7] {
                    q3[q8] -= 1;
                    if q3[q8] == 0 {
                        q5.push(q8);
                    }
                }
            }
            if q5.len() == q4.len() { q5 } else { Vec::new() }
        }
        let aa = n as usize;
        let bb = m as usize;
        let mut cc = group;
        let mut dd = bb;
        for ee in cc.iter_mut() {
            if *ee < 0 {
                *ee = dd as i32;
                dd += 1;
            }
        }
        let ee = aa + dd;
        let mut ff = vec![Vec::new(); ee];
        for (gg, &hh) in cc.iter().enumerate() {
            ff[hh as usize].push(gg);
        }
        let mut ii = vec![Vec::new(); aa];
        let mut jj = vec![0; aa];
        let mut kk = vec![Vec::new(); ee];
        let mut ll = vec![0; ee];
        for mm in 0..aa {
            for &nn in &before_items[mm] {
                let nn = nn as usize;
                if cc[mm] == cc[nn] {
                    jj[mm] += 1;
                    ii[nn].push(mm);
                } else {
                    ll[cc[mm] as usize] += 1;
                    kk[cc[nn] as usize].push(cc[mm] as usize);
                }
            }
        }
        let oo: Vec<usize> = (0..ee).collect();
        let pp = q1(&kk, &mut ll, &oo);
        if pp.is_empty() {
            return Vec::new();
        }
        let mut qq = Vec::with_capacity(aa);
        for rr in pp {
            let ss = &ff[rr];
            let tt = q1(&ii, &mut jj, ss);
            if tt.len() != ss.len() {
                return Vec::new();
            }
            qq.extend(tt.into_iter().map(|uu| uu as i32));
        }
        qq
    }
}
