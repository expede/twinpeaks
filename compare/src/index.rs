//! Commitment layouts as hash trees over a log's leaves.
//!
//! Every index compared here (an MMR with any lag, a Merkle skew-binary list
//! in its variants) is a tree of keyed BLAKE3 nodes over leaf hashes, so one
//! engine proves and verifies all of them. A proof of the leaves `[a, b)`
//! against any node ships the hash of every maximal subtree outside `[a, b)` in
//! depth-first order, and the verifier rebuilds the node from those and the
//! revealed leaves.
//!
//! - **MMR** (lag `ℓ`): peaks of `n - ℓ`, then the `ℓ` newest leaves; tops are
//!   bagged oldest first, `B_j = H(B_{j-1}, T_j)`, under one σ.
//! - **Skew list**: the canonical skew-binary decomposition of `n` into
//!   complete trees of `2^h - 1` items, largest first. Every node holds an
//!   item, in post-order, so a tree's root item is its newest commit.
//!   - Node hash, _compact_: `H(item ‖ H(L ‖ R))` (the PDF's choice: the
//!     children travel as one digest), or _plain_: `H(item ‖ L ‖ R)` (no
//!     hash-only step at all).
//!   - Trees under one σ, _bag_ (the PDF): fold the tree roots oldest first
//!     through hash-only bag nodes; or _chain_: each tree root also hashes the
//!     previous trees' commitment, `root_j = H(item ‖ … ‖ root_{j-1})`, so every
//!     node is an item.
//!
//! Designs that sign each top separately use the top itself as the root.

use twinpeaks::{NodeHash, domain::K_NODE, hash_node, peaks};

/// How a skew list combines its trees under one signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Tops {
    /// Oldest-first fold through hash-only bag nodes (the PDF).
    Bag,
    /// Each tree root hashes the previous trees' commitment.
    Chain,
}

/// The index over a log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Layout {
    /// MMR whose `lag` newest leaves stay out as singleton tops.
    Mmr { lag: u64 },
    /// Merkle skew-binary random-access list.
    Skew { compact: bool, tops: Tops },
}

impl Layout {
    pub fn label(&self) -> String {
        match self {
            Self::Mmr { lag: 0 } => "MMR".into(),
            Self::Mmr { lag } => format!("MMR, lag {lag}"),
            Self::Skew { compact, tops } => format!(
                "skew ({}, {})",
                if *compact { "compact" } else { "plain" },
                match tops {
                    Tops::Bag => "bag",
                    Tops::Chain => "chained",
                }
            ),
        }
    }
}

/// A node of the hash tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Leaf(u64),
    /// MMR subtree of height `h >= 1` starting at `p`.
    Peak(u8, u64),
    /// Skew tree of height `h >= 2` starting at `base`, hashed on its own.
    Tree(u8, u64),
    /// The `H(L ‖ R)` step of a compact skew tree of height `h >= 2`.
    Inner(u8, u64),
    /// Oldest-first fold of tops `0..=j`, `j >= 1` (hash-only).
    Bag(usize),
    /// Top `j >= 1` chained to the commitment of tops `0..j`.
    Chain(usize),
}

/// The structure after `n` leaves.
#[derive(Clone, Debug)]
pub struct View {
    layout: Layout,
    tops: Vec<Node>,
}

fn mmr_node(h: u8, p: u64) -> Node {
    if h == 0 {
        Node::Leaf(p)
    } else {
        Node::Peak(h, p)
    }
}

fn skew_node(h: u8, base: u64) -> Node {
    if h == 1 {
        Node::Leaf(base)
    } else {
        Node::Tree(h, base)
    }
}

/// Canonical skew-binary tree heights of `n`, largest first.
pub fn skew_heights(mut n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    let mut h: u32 = 64 - n.leading_zeros() + 1;
    while n > 0 {
        while h > 0 && (1u128 << h) - 1 > u128::from(n) {
            h -= 1;
        }

        out.push(h as u8);
        n -= (1u64 << h) - 1;
    }

    out
}

/// `H(c_0 ‖ c_1 ‖ …)` keyed as a node; two children is exactly `hash_node`.
pub fn hash_children(children: &[NodeHash]) -> NodeHash {
    if let [l, r] = children {
        return hash_node(l, r);
    }

    let mut h = blake3::Hasher::new_keyed(&K_NODE);
    for c in children {
        h.update(&c.0);
    }

    NodeHash(*h.finalize().as_bytes())
}

impl View {
    pub fn new(layout: Layout, n: u64) -> Self {
        let tops = match layout {
            Layout::Mmr { lag } => {
                let a = n.saturating_sub(lag);
                peaks(a)
                    .as_slice()
                    .iter()
                    .map(|p| mmr_node(p.height, p.start))
                    .chain((a..n).map(Node::Leaf))
                    .collect()
            }

            Layout::Skew { .. } => {
                let mut pos = 0;
                skew_heights(n)
                    .into_iter()
                    .map(|h| {
                        let node = skew_node(h, pos);
                        pos += (1u64 << h) - 1;
                        node
                    })
                    .collect()
            }
        };
        Self { layout, tops }
    }

    pub fn tops(&self) -> &[Node] {
        &self.tops
    }

    /// The root one σ signs.
    pub fn root(&self) -> Node {
        let last = self.tops.len() - 1;
        match (last, self.layout) {
            (0, _) => self.tops[0],
            (
                _,
                Layout::Skew {
                    tops: Tops::Chain, ..
                },
            ) => Node::Chain(last),
            _ => Node::Bag(last),
        }
    }

    /// Leaf positions `[lo, hi)` under `node`.
    pub fn range(&self, node: Node) -> (u64, u64) {
        match node {
            Node::Leaf(i) => (i, i + 1),
            Node::Peak(h, p) => (p, p + (1u64 << h)),
            Node::Tree(h, b) => (b, b + (1u64 << h) - 1),
            Node::Inner(h, b) => (b, b + (1u64 << h) - 2),
            Node::Bag(j) | Node::Chain(j) => (0, self.range(self.tops[j]).1),
        }
    }

    /// The children of a skew tree root, by node hash.
    fn tree_children(&self, h: u8, b: u64) -> Vec<Node> {
        let item = Node::Leaf(b + (1u64 << h) - 2);
        let half = (1u64 << (h - 1)) - 1;
        match self.layout {
            Layout::Skew { compact: true, .. } => vec![item, Node::Inner(h, b)],
            _ => vec![item, skew_node(h - 1, b), skew_node(h - 1, b + half)],
        }
    }

    pub fn children(&self, node: Node) -> Option<Vec<Node>> {
        match node {
            Node::Leaf(_) => None,
            Node::Peak(h, p) => Some(vec![
                mmr_node(h - 1, p),
                mmr_node(h - 1, p + (1u64 << (h - 1))),
            ]),
            Node::Tree(h, b) => Some(self.tree_children(h, b)),
            Node::Inner(h, b) => {
                let half = (1u64 << (h - 1)) - 1;
                Some(vec![skew_node(h - 1, b), skew_node(h - 1, b + half)])
            }

            Node::Bag(j) => {
                let left = if j == 1 {
                    self.tops[0]
                } else {
                    Node::Bag(j - 1)
                };
                Some(vec![left, self.tops[j]])
            }

            Node::Chain(j) => {
                let prev = if j == 1 {
                    self.tops[0]
                } else {
                    Node::Chain(j - 1)
                };
                let mut out = match self.tops[j] {
                    Node::Tree(h, b) => self.tree_children(h, b),
                    leaf => vec![leaf],
                };
                out.push(prev);
                Some(out)
            }
        }
    }

    /// Digests a proof of `[a, b)` against `node` ships. Subtrees wholly
    /// inside or wholly outside are not descended, so this is fast.
    pub fn digests(&self, node: Node, a: u64, b: u64) -> u64 {
        let (lo, hi) = self.range(node);
        if hi <= a || lo >= b {
            return 1;
        }

        if a <= lo && hi <= b {
            return 0;
        }

        self.children(node)
            .expect("partial overlap implies an inner node")
            .into_iter()
            .map(|c| self.digests(c, a, b))
            .sum()
    }

    /// The top containing leaf `i`.
    pub fn top_of(&self, i: u64) -> Node {
        *self
            .tops
            .iter()
            .find(|&&t| {
                let (lo, hi) = self.range(t);
                lo <= i && i < hi
            })
            .expect("i < n")
    }
}

/// Hashes of every node for a growing log, for any layout.
#[derive(Clone, Debug)]
pub struct Store {
    layout: Layout,
    leaves: Vec<NodeHash>,
    /// MMR: `levels[h][i]` is the hash of `Peak(h, i << h)`.
    levels: Vec<Vec<NodeHash>>,
    /// Skew: hash of the tree whose root item is `i` (not chained).
    sub: Vec<NodeHash>,
    /// Skew: current trees as `(height, base)`, oldest first.
    trees: Vec<(u8, u64)>,
}

impl Store {
    pub fn new(layout: Layout) -> Self {
        Self {
            layout,
            leaves: Vec::new(),
            levels: Vec::new(),
            sub: Vec::new(),
            trees: Vec::new(),
        }
    }

    pub fn len(&self) -> u64 {
        self.leaves.len() as u64
    }

    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }

    pub fn push(&mut self, leaf: NodeHash) {
        let i = self.len();
        self.leaves.push(leaf);
        match self.layout {
            Layout::Mmr { .. } => {
                let (mut h, mut node) = (0usize, leaf);
                loop {
                    if self.levels.len() == h {
                        self.levels.push(Vec::new());
                    }

                    self.levels[h].push(node);
                    let idx = self.levels[h].len();
                    if idx % 2 == 1 {
                        break;
                    }

                    node = hash_node(&self.levels[h][idx - 2], &self.levels[h][idx - 1]);
                    h += 1;
                }
            }

            Layout::Skew { compact, .. } => {
                let k = self.trees.len();
                let merge = k >= 2 && self.trees[k - 1].0 == self.trees[k - 2].0;
                if merge {
                    let (hr, br) = self.trees.pop().expect("two trees");
                    let (_, bl) = self.trees.pop().expect("two trees");
                    let left = self.sub[(br - 1) as usize];
                    let right = self.sub[(i - 1) as usize];
                    self.sub.push(if compact {
                        hash_node(&leaf, &hash_node(&left, &right))
                    } else {
                        hash_children(&[leaf, left, right])
                    });
                    self.trees.push((hr + 1, bl));
                } else {
                    self.sub.push(leaf);
                    self.trees.push((1, i));
                }
            }
        }
    }

    /// Hash of `node` in `view` (built for some `n <= len`).
    pub fn hash(&self, view: &View, node: Node) -> NodeHash {
        match node {
            Node::Leaf(i) => self.leaves[i as usize],
            Node::Peak(h, p) => self.levels[h as usize][(p >> h) as usize],
            Node::Tree(h, b) => self.sub[(b + (1u64 << h) - 2) as usize],
            Node::Inner(..) | Node::Bag(_) | Node::Chain(_) => {
                let cs: Vec<NodeHash> = view
                    .children(node)
                    .expect("inner node")
                    .into_iter()
                    .map(|c| self.hash(view, c))
                    .collect();
                hash_children(&cs)
            }
        }
    }

    /// Digests proving `[a, b)` against `node`, depth first.
    pub fn prove(&self, view: &View, node: Node, a: u64, b: u64, out: &mut Vec<NodeHash>) {
        let (lo, hi) = view.range(node);
        if hi <= a || lo >= b {
            out.push(self.hash(view, node));
        } else if !(a <= lo && hi <= b) {
            for c in view
                .children(node)
                .expect("partial overlap implies an inner node")
            {
                self.prove(view, c, a, b, out);
            }
        }
    }
}

/// Rebuild `node` from the revealed leaf hashes of `[a, b)` (indexed by
/// position: `leaves[i - a]`) and a proof's digests, consuming the digests in
/// depth-first order. Position order and depth-first order differ for a skew
/// list, whose root item is its newest. `None` if they don't fit.
pub fn rebuild(
    view: &View,
    node: Node,
    a: u64,
    b: u64,
    leaves: &[NodeHash],
    digests: &mut impl Iterator<Item = NodeHash>,
) -> Option<NodeHash> {
    let (lo, hi) = view.range(node);
    if hi <= a || lo >= b {
        return digests.next();
    }

    match view.children(node) {
        None => leaves.get((lo - a) as usize).copied(),
        Some(cs) => {
            let hs = cs
                .into_iter()
                .map(|c| rebuild(view, c, a, b, leaves, digests))
                .collect::<Option<Vec<NodeHash>>>()?;
            Some(hash_children(&hs))
        }
    }
}

/// The skew variants measured.
pub const SKEW_VARIANTS: [Layout; 4] = [
    Layout::Skew {
        compact: true,
        tops: Tops::Bag,
    },
    Layout::Skew {
        compact: false,
        tops: Tops::Bag,
    },
    Layout::Skew {
        compact: true,
        tops: Tops::Chain,
    },
    Layout::Skew {
        compact: false,
        tops: Tops::Chain,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::single_root;
    use twinpeaks::{Digest, Seed, hash_leaf};

    fn leaf(i: u64) -> NodeHash {
        hash_leaf(
            &Digest(*blake3::hash(&i.to_le_bytes()).as_bytes()),
            &Seed([0; 16]),
        )
    }

    #[test]
    fn skew_heights_are_canonical_and_match_incremental_merges() {
        let mut store = Store::new(SKEW_VARIANTS[0]);
        for n in 1..3000u64 {
            store.push(leaf(n - 1));
            let hs = skew_heights(n);
            assert_eq!(hs.iter().map(|&h| (1u64 << h) - 1).sum::<u64>(), n);
            let incremental: Vec<u8> = store.trees.iter().map(|&(h, _)| h).collect();
            assert_eq!(hs, incremental, "n={n}");
        }
    }

    #[test]
    fn mmr_digest_counts_match_the_single_root_model() {
        for lag in [0u64, 2] {
            for n in 1..200u64 {
                let view = View::new(Layout::Mmr { lag }, n);
                for a in 0..n {
                    for b in [a + 1, n] {
                        assert_eq!(
                            view.digests(view.root(), a, b),
                            single_root::shape_lag(n, a, b, lag).digests,
                            "lag {lag} n {n} [{a},{b})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_layout_proves_and_rebuilds_every_range() {
        let layouts = [Layout::Mmr { lag: 0 }, Layout::Mmr { lag: 2 }];
        for layout in layouts.into_iter().chain(SKEW_VARIANTS) {
            let mut store = Store::new(layout);
            for n in 1..=48u64 {
                store.push(leaf(n - 1));
                let view = View::new(layout, n);
                let root = store.hash(&view, view.root());
                for a in 0..n {
                    for b in a + 1..=n {
                        let mut ds = Vec::new();
                        store.prove(&view, view.root(), a, b, &mut ds);
                        assert_eq!(ds.len() as u64, view.digests(view.root(), a, b));
                        let ls: Vec<NodeHash> = (a..b).map(leaf).collect();
                        let mut it = ds.into_iter();
                        let got = rebuild(&view, view.root(), a, b, &ls, &mut it);
                        assert_eq!(got, Some(root), "{layout:?} n {n} [{a},{b})");
                        assert!(it.next().is_none());
                    }
                }
            }
        }
    }

    #[test]
    fn compact_skew_bounds_the_newest_two() {
        for n in 3..3000u64 {
            let view = View::new(SKEW_VARIANTS[0], n);
            assert!(view.digests(view.root(), n - 1, n) <= 2, "n={n}");
            assert!(view.digests(view.root(), n - 2, n - 1) <= 4, "n={n}");
        }
    }
}

#[cfg(test)]
mod chain_tests {
    use super::*;

    #[test]
    fn chained_roots_have_no_hash_only_nodes() {
        // Every node a chained, plain skew list visits from the root is an
        // item or a subtree of items: no Inner, no Bag.
        let layout = Layout::Skew {
            compact: false,
            tops: Tops::Chain,
        };
        for n in 1..500u64 {
            let view = View::new(layout, n);
            let mut stack = vec![view.root()];
            while let Some(node) = stack.pop() {
                assert!(
                    !matches!(node, Node::Inner(..) | Node::Bag(_)),
                    "n={n}: {node:?}"
                );
                if let Some(cs) = view.children(node) {
                    stack.extend(cs);
                }
            }
        }
    }
}
