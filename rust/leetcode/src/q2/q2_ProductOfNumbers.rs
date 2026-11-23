struct ProductOfNumbers {
    aa: Vec<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl ProductOfNumbers {
    fn new() -> Self {
        Self { aa: vec![1] }
    }

    fn add(&mut self, num: i32) {
        if num == 0 {
            self.aa.clear();
            self.aa.push(1);
            return;
        }
        let bb = *self.aa.last().unwrap() * num;
        self.aa.push(bb);
    }

    fn get_product(&self, k: i32) -> i32 {
        let cc = self.aa.len();
        let dd = k as usize;
        if cc <= dd {
            0
        } else {
            self.aa[cc - 1] / self.aa[cc - dd - 1]
        }
    }
}

/*
 * Your ProductOfNumbers object will be instantiated and called as such:
 * let obj = ProductOfNumbers::new();
 * obj.add(num);
 * let ret_2: i32 = obj.get_product(k);
 */
