// SPDX-License-Identifier: GPL-2.0-only
//! A polynomial in two directions as its Bernstein coefficients (#4405).
//!
//! The smallest and the largest coefficient limit the values on the full unit square. The space
//! between them and the values becomes four times smaller each time a piece is divided in two along
//! both directions.

/// The coefficients: one row for each step along `v`, and in it one number for each step along `u`.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::kernel::body_queries) struct Net {
    rows: Vec<Vec<f64>>,
}

/// The direction of a derivative or of a division.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::kernel::body_queries) enum Along {
    U,
    V,
}

impl Net {
    pub(in crate::kernel::body_queries) fn new(rows: Vec<Vec<f64>>) -> Self {
        Self { rows }
    }

    /// The degrees along `u` and along `v`.
    fn degrees(&self) -> [usize; 2] {
        [self.rows[0].len() - 1, self.rows.len() - 1]
    }

    /// The same polynomial with a degree of 2 or more in each direction, thus it has the second
    /// derivatives.
    pub(in crate::kernel::body_queries) fn with_second_degree(self) -> Self {
        let up = |net: Self| Self::new(net.rows.iter().map(|row| elevated(row)).collect());
        up(up(self).turned()).turned()
    }

    pub(in crate::kernel::body_queries) fn derivative(&self, along: Along) -> Self {
        let step = |row: &Vec<f64>| {
            let degree = (row.len() - 1) as f64;
            row.windows(2)
                .map(|ends| degree * (ends[1] - ends[0]))
                .collect()
        };
        match along {
            Along::U => Self::new(self.rows.iter().map(step).collect()),
            Along::V => self.turned().derivative(Along::U).turned(),
        }
    }

    pub(in crate::kernel::body_queries) fn times(&self, other: &Self) -> Self {
        let ([au, av], [bu, bv]) = (self.degrees(), other.degrees());
        let (a, b) = (self.weighted(1.0), other.weighted(1.0));
        let mut rows = vec![vec![0.0; au + bu + 1]; av + bv + 1];
        for (row_a, a) in a.rows.iter().enumerate() {
            for (row_b, b) in b.rows.iter().enumerate() {
                add_product(&mut rows[row_a + row_b], a, b);
            }
        }
        Self::new(rows).weighted(-1.0)
    }

    /// Each coefficient times (or divided by) its binomial numbers.
    fn weighted(&self, power: f64) -> Self {
        let [u, v] = self.degrees().map(binomials);
        let rows = self.rows.iter().zip(&v).map(|(row, v)| {
            let row = row.iter().zip(&u);
            row.map(|(value, u)| value * (u * v).powf(power)).collect()
        });
        Self::new(rows.collect())
    }

    /// `self` plus `factor` times `other`, which has the same degrees.
    pub(in crate::kernel::body_queries) fn plus(mut self, factor: f64, other: &Self) -> Self {
        debug_assert_eq!(self.degrees(), other.degrees());
        for (row, others) in self.rows.iter_mut().zip(&other.rows) {
            for (value, other) in row.iter_mut().zip(others) {
                *value += factor * other;
            }
        }
        self
    }

    pub(in crate::kernel::body_queries) fn coefficients(&self) -> impl Iterator<Item = f64> {
        self.rows.iter().flatten().copied()
    }

    /// The limits of the values.
    pub(in crate::kernel::body_queries) fn limits(&self) -> [f64; 2] {
        let values = self.rows.iter().flatten();
        values.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], it| {
            [low.min(*it), high.max(*it)]
        })
    }

    /// The values at the four corners: `(0, 0)`, `(1, 0)`, `(0, 1)`, and `(1, 1)`.
    pub(in crate::kernel::body_queries) fn corners(&self) -> [f64; 4] {
        let [u, v] = self.degrees();
        [(0, 0), (0, u), (v, 0), (v, u)].map(|(row, column)| self.rows[row][column])
    }

    /// The two halves along a direction.
    pub(in crate::kernel::body_queries) fn split(&self, along: Along) -> [Self; 2] {
        match along {
            Along::U => {
                let (low, high) = self.rows.iter().map(|row| halves(row)).unzip();
                [Self::new(low), Self::new(high)]
            }
            Along::V => self.turned().split(Along::U).map(|half| half.turned()),
        }
    }

    fn turned(&self) -> Self {
        let column = |at: usize| self.rows.iter().map(|row| row[at]).collect();
        Self::new((0..self.rows[0].len()).map(column).collect())
    }
}

fn add_product(into: &mut [f64], a: &[f64], b: &[f64]) {
    for (at, a) in a.iter().enumerate() {
        for (into, b) in into[at..].iter_mut().zip(b) {
            *into += a * b;
        }
    }
}

fn binomials(degree: usize) -> Vec<f64> {
    let next = |value: &mut f64, step: usize| {
        let now = *value;
        *value = now * (degree - step) as f64 / (step + 1) as f64;
        Some(now)
    };
    (0..=degree).scan(1.0, next).collect()
}

fn elevated(row: &[f64]) -> Vec<f64> {
    if row.len() > 2 {
        return row.to_vec();
    }
    let (first, last) = (row[0], row[row.len() - 1]);
    vec![first, 0.5 * (first + last), last]
}

/// The coefficients of the two halves (de Casteljau).
fn halves(row: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut high = row.to_vec();
    let mut low = Vec::with_capacity(row.len());
    for left in (0..row.len()).rev() {
        low.push(high[0]);
        for at in 0..left {
            high[at] = 0.5 * (high[at] + high[at + 1]);
        }
    }
    (low, high)
}

#[cfg(test)]
#[path = "bernstein_net_tests.rs"]
mod tests;
