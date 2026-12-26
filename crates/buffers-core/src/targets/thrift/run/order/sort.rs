//! A stable order for the declarations of one file: proto order, except that a
//! declaration moves up when an earlier one needs it.

/// The order to emit `deps.len()` declarations in, as a permutation of their
/// indices. `deps[i]` lists what declaration `i` must come after.
///
/// Declarations stay in their own order unless an earlier one needs a later one,
/// which is then emitted just before it. Declarations that need each other,
/// directly or through others, cannot all come first: they keep their relative
/// order and their mutual needs are ignored. Nothing depends on a hash order.
pub fn order(deps: &[Vec<usize>]) -> Vec<usize> {
    let comp = components(deps);
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); deps.len()];
    for (i, c) in comp.iter().enumerate() {
        members[*c].push(i);
    }
    let mut walk = Walk {
        deps,
        comp: &comp,
        members: &members,
        done: vec![false; deps.len()],
        out: Vec::with_capacity(deps.len()),
    };
    for i in 0..deps.len() {
        walk.emit(i);
    }
    walk.out
}

/// The state of one ordering.
struct Walk<'a> {
    /// What each declaration needs.
    deps: &'a [Vec<usize>],
    /// The cycle group of each declaration.
    comp: &'a [usize],
    /// The declarations of each group, in proto order.
    members: &'a [Vec<usize>],
    /// Whether a declaration has been taken.
    done: Vec<bool>,
    /// The order so far.
    out: Vec<usize>,
}

impl Walk<'_> {
    /// Emits a declaration after everything outside its cycle group it needs.
    fn emit(&mut self, i: usize) {
        if self.done[i] {
            return;
        }
        self.done[i] = true;
        let mut needs: Vec<usize> = self.deps[i]
            .iter()
            .copied()
            .filter(|d| self.comp[*d] != self.comp[i])
            .collect();
        needs.sort_unstable();
        needs.dedup();
        for d in needs {
            // A group member is never emitted before the members that precede
            // it in proto order, so a cycle keeps its order.
            let group = self.members[self.comp[d]].clone();
            for m in group.into_iter().take_while(|m| *m <= d) {
                self.emit(m);
            }
        }
        self.out.push(i);
    }
}

/// The strongly connected component of each declaration, as an index in 0..n.
fn components(deps: &[Vec<usize>]) -> Vec<usize> {
    let n = deps.len();
    let mut t = Tarjan {
        deps,
        index: vec![usize::MAX; n],
        low: vec![0; n],
        on: vec![false; n],
        stack: Vec::new(),
        comp: vec![usize::MAX; n],
        next: 0,
        counter: 0,
    };
    for i in 0..n {
        if t.index[i] == usize::MAX {
            t.visit(i);
        }
    }
    t.comp
}

/// Tarjan's algorithm over the needs of each declaration.
struct Tarjan<'a> {
    /// What each declaration needs.
    deps: &'a [Vec<usize>],
    /// The visit number of each declaration.
    index: Vec<usize>,
    /// The lowest visit number it reaches.
    low: Vec<usize>,
    /// Whether it is on the stack.
    on: Vec<bool>,
    /// The open declarations.
    stack: Vec<usize>,
    /// The result.
    comp: Vec<usize>,
    /// The next group number.
    next: usize,
    /// The next visit number.
    counter: usize,
}

impl Tarjan<'_> {
    /// Visits one declaration and what it needs.
    fn visit(&mut self, v: usize) {
        self.index[v] = self.counter;
        self.low[v] = self.counter;
        self.counter += 1;
        self.stack.push(v);
        self.on[v] = true;
        for &w in &self.deps[v] {
            if self.index[w] == usize::MAX {
                self.visit(w);
                self.low[v] = self.low[v].min(self.low[w]);
            } else if self.on[w] {
                self.low[v] = self.low[v].min(self.index[w]);
            }
        }
        if self.low[v] == self.index[v] {
            while let Some(w) = self.stack.pop() {
                self.on[w] = false;
                self.comp[w] = self.next;
                if w == v {
                    break;
                }
            }
            self.next += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn nothing_needed_keeps_the_order() {
        assert_eq!(order(&[vec![], vec![], vec![]]), [0, 1, 2]);
        assert!(order(&[]).is_empty());
    }

    #[test]
    fn a_later_need_moves_up_only_as_far_as_needed() {
        // 0 needs 2; 1 is untouched.
        assert_eq!(order(&[vec![2], vec![], vec![]]), [2, 0, 1]);
        // 0 needs 1, which needs 3.
        assert_eq!(order(&[vec![1], vec![3], vec![], vec![]]), [3, 1, 0, 2]);
    }

    #[test]
    fn an_earlier_need_changes_nothing() {
        assert_eq!(order(&[vec![], vec![0], vec![1, 0]]), [0, 1, 2]);
    }

    #[test]
    fn a_cycle_and_a_self_need_keep_their_order() {
        assert_eq!(order(&[vec![0]]), [0]);
        assert_eq!(order(&[vec![1], vec![0]]), [0, 1]);
        assert_eq!(order(&[vec![1], vec![], vec![0]]), [1, 0, 2]);
        assert_eq!(order(&[vec![2], vec![0], vec![1]]), [0, 1, 2]);
    }

    #[test]
    fn a_cycle_is_not_split_by_something_outside() {
        // 0 needs 2; 1 and 2 need each other: 1 comes up with 2, in order.
        assert_eq!(order(&[vec![2], vec![2], vec![1]]), [1, 2, 0]);
        // 0 and 2 are a cycle with 1 between them.
        assert_eq!(order(&[vec![2], vec![], vec![0]]), [0, 1, 2]);
    }

    #[test]
    fn a_cycle_needing_a_later_declaration_gets_it_first() {
        assert_eq!(order(&[vec![1, 2], vec![0], vec![]]), [2, 0, 1]);
    }
}
