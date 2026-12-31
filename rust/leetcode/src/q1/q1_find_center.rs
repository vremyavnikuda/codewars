impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let aa = edges[0][0];
        let bb = edges[0][1];
        let cc = edges[1][0];
        let dd = edges[1][1];
        if aa == cc || aa == dd { aa } else { bb }
    }
}
