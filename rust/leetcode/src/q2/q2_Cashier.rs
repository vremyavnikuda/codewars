use std::cell::Cell;

struct Cashier {
    prices: [i32; 201],
    n: i32,
    remaining: Cell<i32>,
    factor: f64,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut aa = [0; 201];
        for (bb, cc) in products.into_iter().zip(prices) {
            aa[bb as usize] = cc;
        }
        Self {
            prices: aa,
            n,
            remaining: Cell::new(n),
            factor: f64::from(100 - discount) / 100.0,
        }
    }

    fn get_bill(&self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let aa: i32 = product
            .into_iter()
            .zip(amount)
            .map(|(bb, cc)| self.prices[bb as usize] * cc)
            .sum();
        let dd = self.remaining.get() - 1;
        if dd == 0 {
            self.remaining.set(self.n);
            f64::from(aa) * self.factor
        } else {
            self.remaining.set(dd);
            f64::from(aa)
        }
    }
}

#[test]
fn discounts_every_nth_bill() {
    let aa = Cashier::new(2, 25, vec![200, 1], vec![7, 2]);
    for bb in [25.0, 18.75, 25.0, 18.75] {
        assert_eq!(aa.get_bill(vec![1, 200], vec![2, 3]), bb);
    }
}
