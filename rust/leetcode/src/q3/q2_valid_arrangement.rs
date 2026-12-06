impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        if pairs.is_empty() {
            return Vec::new();
        }
        let mut aa: std::collections::HashMap<i32, Vec<i32>> = std::collections::HashMap::new();
        let mut bb: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
        for cc in &pairs {
            aa.entry(cc[0]).or_default().push(cc[1]);
            *bb.entry(cc[1]).or_default() += 1;
        }
        let mut dd = pairs[0][0];
        for (ee, ff) in &aa {
            if ff.len() as i32 == bb.get(ee).copied().unwrap_or(0) + 1 {
                dd = *ee;
                break;
            }
        }
        let mut gg = vec![dd];
        let mut hh: Vec<i32> = Vec::with_capacity(pairs.len() + 1);
        while let Some(&ii) = gg.last() {
            if let Some(jj) = aa.get_mut(&ii).and_then(|kk| kk.pop()) {
                gg.push(jj);
            } else {
                gg.pop();
                hh.push(ii);
            }
        }
        hh.reverse();
        hh.windows(2).map(|mm| vec![mm[0], mm[1]]).collect()
    }
}
