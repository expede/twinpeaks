//! Sorted, disjoint half-open `u64` intervals.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntervalSet(Vec<(u64, u64)>);

impl IntervalSet {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn single(lo: u64, hi: u64) -> Self {
        let mut s = Self::new();
        s.insert(lo, hi);
        s
    }

    pub fn as_slice(&self) -> &[(u64, u64)] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn measure(&self) -> u64 {
        self.0.iter().map(|(lo, hi)| hi - lo).sum()
    }

    pub fn insert(&mut self, lo: u64, hi: u64) {
        if lo >= hi {
            return;
        }

        let (mut lo, mut hi) = (lo, hi);
        let mut out = Vec::with_capacity(self.0.len() + 1);
        let mut placed = false;
        for &(a, b) in &self.0 {
            if b < lo {
                out.push((a, b));
            } else if hi < a {
                if !placed {
                    out.push((lo, hi));
                    placed = true;
                }
                out.push((a, b));
            } else {
                lo = lo.min(a);
                hi = hi.max(b);
            }
        }

        if !placed {
            out.push((lo, hi));
        }

        self.0 = out;
    }

    pub fn union(&mut self, other: &Self) {
        for &(lo, hi) in &other.0 {
            self.insert(lo, hi);
        }
    }

    /// `self ∩ [lo, hi)`.
    pub fn clip(&self, lo: u64, hi: u64) -> Self {
        Self(
            self.0
                .iter()
                .filter_map(|&(a, b)| {
                    let (a, b) = (a.max(lo), b.min(hi));
                    (a < b).then_some((a, b))
                })
                .collect(),
        )
    }

    /// `self \ other`.
    pub fn minus(&self, other: &Self) -> Self {
        let mut out = Vec::new();
        for &(a, b) in &self.0 {
            let mut cur = a;
            for &(c, d) in &other.0 {
                if d <= cur || c >= b {
                    continue;
                }

                if c > cur {
                    out.push((cur, c));
                }

                cur = cur.max(d);
                if cur >= b {
                    break;
                }
            }

            if cur < b {
                out.push((cur, b));
            }
        }

        Self(out)
    }

    pub fn intersect(&self, other: &Self) -> Self {
        let mut out = Self::new();
        for &(lo, hi) in &other.0 {
            for &(a, b) in self.clip(lo, hi).as_slice() {
                out.insert(a, b);
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_merges_touching() {
        let mut s = IntervalSet::new();
        s.insert(5, 7);
        s.insert(0, 2);
        s.insert(2, 5);
        assert_eq!(s.as_slice(), &[(0, 7)]);
    }

    #[test]
    fn minus_and_intersect() {
        let mut s = IntervalSet::single(0, 10);
        s.insert(20, 30);
        let mut o = IntervalSet::single(3, 5);
        o.insert(8, 22);
        assert_eq!(s.minus(&o).as_slice(), &[(0, 3), (5, 8), (22, 30)]);
        assert_eq!(s.intersect(&o).as_slice(), &[(3, 5), (8, 10), (20, 22)]);
        assert_eq!(s.measure(), 20);
    }
}
