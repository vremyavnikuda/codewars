impl Solution {
    pub fn maximum_sale_items(items: Vec<Vec<i32>>, budget: i32) -> i32 {
        let mut aa = items;
        let Some(bb) = aa.iter().map(|cc| cc[1]).min() else {
            return 0;
        };
        if budget < bb {
            return 0;
        }
        for cc in 0..aa.len() {
            while aa[cc][0] > 0 {
                let dd = (aa[cc][0] - 1) as usize;
                if aa[dd][0] < 0 {
                    break;
                }
                aa.swap(cc, dd);
                aa[dd][0] = -1;
            }
        }
        for cc in 0..aa.len() {
            let dd = aa[cc][0];
            if dd > 0 {
                aa[(dd - 1) as usize][0] -= 1;
            }
        }
        for cc in 0..aa.len() {
            if aa[cc][0] < 0 {
                aa[cc][0] = aa[cc..].iter().step_by(cc + 1).map(|dd| dd[0].min(0)).sum();
            }
        }
        for cc in 0..aa.len() {
            let dd = aa[cc][0];
            if dd > 0 {
                aa[cc][0] = aa[(dd - 1) as usize][0];
            }
        }
        aa.retain(|cc| cc[0] < -1 && cc[1] <= budget && cc[1] - bb < bb);
        aa.sort_unstable_by_key(|cc| cc[1]);
        let mut ee = budget;
        let mut ff = 0;
        for cc in &aa {
            if ee < cc[1] {
                break;
            }
            let dd = (-cc[0] - 1).min(ee / cc[1]);
            ee -= dd * cc[1];
            ff += 2 * dd;
        }
        ff + ee / bb
    }
}

#[cfg(test)]
#[test]
fn sale_pairs() {
    assert_eq!(
        Solution::maximum_sale_items(
            vec![
                vec![3, 4],
                vec![3, 3],
                vec![1, 4],
                vec![2, 5],
                vec![6, 5],
                vec![3, 2]
            ],
            14,
        ),
        11
    );
}
