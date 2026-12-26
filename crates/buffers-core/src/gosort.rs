//! Go's `sort.Slice`, step for step.
//!
//! `sort.Slice` is a pattern-defeating quicksort and is not stable: equal keys
//! come out in an order that depends on the algorithm. The ledger sorts enum
//! values by number, and `allow_alias` makes equal numbers possible, so a stable
//! sort would be able to write a different file. A target that Go sorted with
//! `sort.Slice` has to use this and not a stable sort, for the same reason. This is a port of `pdqsort_func`
//! of Go 1.27 (`sort/zsortfunc.go`), including its xorshift pivot scatter, which
//! is deterministic.

mod parts;

/// Sorts `v` as Go's `sort.Slice(v, less)` does.
pub fn sort_slice<T>(v: &mut [T], less: impl Fn(&T, &T) -> bool) {
    let n = v.len();
    let limit = (usize::BITS - n.leading_zeros()) as isize;
    let mut s = Sorter { v, less };
    s.pdqsort(0, n as isize, limit);
}

/// The slice and the comparison, addressed by index as Go's lessSwap is.
pub(super) struct Sorter<'a, T, F> {
    /// The data being sorted.
    pub(super) v: &'a mut [T],
    /// The strict order.
    pub(super) less: F,
}

/// What choosePivot learned about the order of the data.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hint {
    /// Nothing is known.
    Unknown,
    /// The data looks sorted.
    Increasing,
    /// The data looks reversed.
    Decreasing,
}

impl<T, F: Fn(&T, &T) -> bool> Sorter<'_, T, F> {
    /// data.Less(i, j).
    pub(super) fn lt(&self, i: isize, j: isize) -> bool {
        (self.less)(&self.v[i as usize], &self.v[j as usize])
    }

    /// data.Swap(i, j).
    pub(super) fn swap(&mut self, i: isize, j: isize) {
        self.v.swap(i as usize, j as usize);
    }

    /// insertionSort_func: sorts data[a:b].
    fn insertion_sort(&mut self, a: isize, b: isize) {
        for i in a + 1..b {
            let mut j = i;
            while j > a && self.lt(j, j - 1) {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
    }

    /// siftDown_func: the heap property on data[lo:hi], root at `first`.
    fn sift_down(&mut self, lo: isize, hi: isize, first: isize) {
        let mut root = lo;
        loop {
            let mut child = 2 * root + 1;
            if child >= hi {
                break;
            }
            if child + 1 < hi && self.lt(first + child, first + child + 1) {
                child += 1;
            }
            if !self.lt(first + root, first + child) {
                return;
            }
            self.swap(first + root, first + child);
            root = child;
        }
    }

    /// heapSort_func.
    fn heap_sort(&mut self, a: isize, b: isize) {
        let first = a;
        let hi = b - a;
        let mut i = (hi - 1) / 2;
        while i >= 0 {
            self.sift_down(i, hi, first);
            i -= 1;
        }
        let mut i = hi - 1;
        while i >= 0 {
            self.swap(first, first + i);
            self.sift_down(0, i, first);
            i -= 1;
        }
    }

    /// pdqsort_func: sorts data[a:b]; `limit` bad pivots are allowed before heapsort.
    pub(super) fn pdqsort(&mut self, mut a: isize, mut b: isize, mut limit: isize) {
        let mut was_balanced = true;
        let mut was_partitioned = true;
        loop {
            let length = b - a;
            if length <= 12 {
                self.insertion_sort(a, b);
                return;
            }
            if limit == 0 {
                self.heap_sort(a, b);
                return;
            }
            if !was_balanced {
                self.break_patterns(a, b);
                limit -= 1;
            }
            let (mut pivot, mut hint) = self.choose_pivot(a, b);
            if hint == Hint::Decreasing {
                self.reverse_range(a, b);
                pivot = (b - 1) - (pivot - a);
                hint = Hint::Increasing;
            }
            if was_balanced
                && was_partitioned
                && hint == Hint::Increasing
                && self.partial_insertion_sort(a, b)
            {
                return;
            }
            if a > 0 && !self.lt(a - 1, pivot) {
                a = self.partition_equal(a, b, pivot);
                continue;
            }
            let (mid, already) = self.partition(a, b, pivot);
            was_partitioned = already;
            let (left, right) = (mid - a, b - mid);
            let threshold = length / 8;
            if left < right {
                was_balanced = left >= threshold;
                self.pdqsort(a, mid, limit);
                a = mid + 1;
            } else {
                was_balanced = right >= threshold;
                self.pdqsort(mid + 1, b, limit);
                b = mid;
            }
        }
    }

    /// reverseRange_func.
    fn reverse_range(&mut self, a: isize, b: isize) {
        let (mut i, mut j) = (a, b - 1);
        while i < j {
            self.swap(i, j);
            i += 1;
            j -= 1;
        }
    }
}
