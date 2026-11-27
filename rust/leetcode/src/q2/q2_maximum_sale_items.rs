impl Solution {
    pub fn maximum_sale_items(items: Vec<Vec<i32>>, budget: i32) -> i32 {
        let mut aa = [0; 1501];
        let mut bb = i32::MAX;
        for cc in &items {
            aa[cc[0] as usize] += 1;
            bb = bb.min(cc[1]);
        }
        if budget < bb {
            return 0;
        }
        for cc in 1..aa.len() {
            if aa[cc] > 0 {
                aa[cc] = aa[cc..].iter().step_by(cc).sum();
            }
        }
        let mut dd = [0; 1501];
        let dd = &mut dd[..=budget as usize];
        for (ee, ff) in dd.iter_mut().enumerate() {
            *ff = ee as i32 / bb;
        }
        for cc in &items {
            let ee = cc[1] as usize;
            let ff = aa[cc[0] as usize];
            if ff <= cc[1] / bb {
                continue;
            }
            for gg in (ee..dd.len()).rev() {
                dd[gg] = dd[gg].max(dd[gg - ee] + ff);
            }
        }
        dd[budget as usize]
    }
}

#[cfg(test)]
#[test]
fn sale_items() {
    assert_eq!(Solution::maximum_sale_items(vec![vec![2, 5]], 4), 0);
    assert_eq!(
        Solution::maximum_sale_items(
            vec![vec![2, 4], vec![3, 2], vec![4, 1], vec![6, 4], vec![12, 4]],
            8
        ),
        10
    );
    assert_eq!(
        Solution::maximum_sale_items(vec![vec![1500, 1]; 1000], 1500),
        1_000_500
    );
}
