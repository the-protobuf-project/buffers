//! The partitioning half of the port: pivot choice, partitions, pattern breaking.

use super::{Hint, Sorter};

impl<T, F: Fn(&T, &T) -> bool> Sorter<'_, T, F> {
    /// partition_func: one quicksort partition around data[pivot].
    pub(in crate::gosort) fn partition(
        &mut self,
        a: isize,
        b: isize,
        pivot: isize,
    ) -> (isize, bool) {
        self.swap(a, pivot);
        let (mut i, mut j) = (a + 1, b - 1);
        while i <= j && self.lt(i, a) {
            i += 1;
        }
        while i <= j && !self.lt(j, a) {
            j -= 1;
        }
        if i > j {
            self.swap(j, a);
            return (j, true);
        }
        self.swap(i, j);
        i += 1;
        j -= 1;
        loop {
            while i <= j && self.lt(i, a) {
                i += 1;
            }
            while i <= j && !self.lt(j, a) {
                j -= 1;
            }
            if i > j {
                break;
            }
            self.swap(i, j);
            i += 1;
            j -= 1;
        }
        self.swap(j, a);
        (j, false)
    }

    /// partitionEqual_func: elements equal to the pivot, then the greater ones.
    pub(in crate::gosort) fn partition_equal(&mut self, a: isize, b: isize, pivot: isize) -> isize {
        self.swap(a, pivot);
        let (mut i, mut j) = (a + 1, b - 1);
        loop {
            while i <= j && !self.lt(a, i) {
                i += 1;
            }
            while i <= j && self.lt(a, j) {
                j -= 1;
            }
            if i > j {
                break;
            }
            self.swap(i, j);
            i += 1;
            j -= 1;
        }
        i
    }

    /// partialInsertionSort_func: true when the data ended up sorted.
    pub(in crate::gosort) fn partial_insertion_sort(&mut self, a: isize, b: isize) -> bool {
        let mut i = a + 1;
        for _ in 0..5 {
            while i < b && !self.lt(i, i - 1) {
                i += 1;
            }
            if i == b {
                return true;
            }
            if b - a < 50 {
                return false;
            }
            self.swap(i, i - 1);
            if i - a >= 2 {
                let mut j = i - 1;
                while j >= 1 {
                    if !self.lt(j, j - 1) {
                        break;
                    }
                    self.swap(j, j - 1);
                    j -= 1;
                }
            }
            if b - i >= 2 {
                let mut j = i + 1;
                while j < b {
                    if !self.lt(j, j - 1) {
                        break;
                    }
                    self.swap(j, j - 1);
                    j += 1;
                }
            }
        }
        false
    }

    /// breakPatterns_func: scatters a few elements with a xorshift seeded by the length.
    pub(in crate::gosort) fn break_patterns(&mut self, a: isize, b: isize) {
        let length = b - a;
        if length < 8 {
            return;
        }
        let mut random = length as u64;
        let modulus = 1usize << (usize::BITS - (length as usize).leading_zeros());
        let mut idx = a + (length / 4) * 2 - 1;
        while idx <= a + (length / 4) * 2 + 1 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let mut other = (random as usize & (modulus - 1)) as isize;
            if other >= length {
                other -= length;
            }
            self.swap(idx, a + other);
            idx += 1;
        }
    }

    /// choosePivot_func: the pivot index and what the sample says about the order.
    pub(in crate::gosort) fn choose_pivot(&mut self, a: isize, b: isize) -> (isize, Hint) {
        let l = b - a;
        let mut swaps = 0;
        let mut i = a + l / 4;
        let mut j = a + l / 4 * 2;
        let mut k = a + l / 4 * 3;
        if l >= 8 {
            if l >= 50 {
                i = self.median(i - 1, i, i + 1, &mut swaps);
                j = self.median(j - 1, j, j + 1, &mut swaps);
                k = self.median(k - 1, k, k + 1, &mut swaps);
            }
            j = self.median(i, j, k, &mut swaps);
        }
        match swaps {
            0 => (j, Hint::Increasing),
            12 => (j, Hint::Decreasing),
            _ => (j, Hint::Unknown),
        }
    }

    /// order2_func: (x, y) with data[x] <= data[y].
    fn order2(&self, a: isize, b: isize, swaps: &mut i32) -> (isize, isize) {
        if self.lt(b, a) {
            *swaps += 1;
            return (b, a);
        }
        (a, b)
    }

    /// median_func: the index of the median of three.
    fn median(&self, a: isize, b: isize, c: isize, swaps: &mut i32) -> isize {
        let (a, b) = self.order2(a, b, swaps);
        let (b, _c) = self.order2(b, c, swaps);
        let (_a, b) = self.order2(a, b, swaps);
        b
    }
}
