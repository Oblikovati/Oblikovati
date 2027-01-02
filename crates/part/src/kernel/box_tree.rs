// SPDX-License-Identifier: GPL-2.0-only
//! A tree of boxes: it finds the items near a line without a look at each item (#4482).
type Vec3 = [f64; 3];

/// The boxes of one end node. Each of them costs less than one more node.
const LEAF_BOXES: usize = 4;

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ItemBox {
    pub(crate) low: Vec3,
    pub(crate) high: Vec3,
}

/// A line with a unit direction, its visible part, and how far beside a box it can go.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoxProbe {
    pub(crate) line: [Vec3; 2],
    pub(crate) span: [f64; 2],
    pub(crate) margin: f64,
}

#[derive(Debug)]
struct Node {
    bounds: ItemBox,
    /// The items of an end node, or the place of the second child. The first child is the next node.
    content: Content,
}

#[derive(Debug)]
enum Content {
    Items { first: usize, end: usize },
    Children { second: usize },
}

/// The boxes of many items. The number of an item is its place in the list that made the tree.
#[derive(Debug)]
pub(crate) struct BoxTree {
    nodes: Vec<Node>,
    items: Vec<(usize, ItemBox)>,
}

impl ItemBox {
    /// A box that each line goes through, for an item whose size nobody knows.
    pub(crate) const EVERYWHERE: Self = Self {
        low: [f64::NEG_INFINITY; 3],
        high: [f64::INFINITY; 3],
    };

    fn around(items: &[(usize, Self)]) -> Self {
        let empty = Self {
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
        };
        items.iter().fold(empty, |sum, (_, item)| Self {
            low: std::array::from_fn(|axis| sum.low[axis].min(item.low[axis])),
            high: std::array::from_fn(|axis| sum.high[axis].max(item.high[axis])),
        })
    }

    fn middle(&self, axis: usize) -> f64 {
        self.low[axis].midpoint(self.high[axis])
    }

    /// The place on the line of `probe` where it comes into the box with its margin.
    fn entry(&self, probe: &BoxProbe) -> Option<f64> {
        let [point, direction] = probe.line;
        let [mut enter, mut leave] = probe.span;
        for axis in 0..3 {
            let low = self.low[axis] - probe.margin - point[axis];
            let high = self.high[axis] + probe.margin - point[axis];
            if direction[axis] == 0.0 {
                if low > 0.0 || high < 0.0 {
                    return None;
                }
                continue;
            }
            let (a, b) = (low / direction[axis], high / direction[axis]);
            (enter, leave) = (enter.max(a.min(b)), leave.min(a.max(b)));
        }
        (enter <= leave).then_some(enter)
    }
}

impl BoxTree {
    /// # Example
    /// `let tree = BoxTree::new(boxes_of_the_faces);`
    pub(crate) fn new(boxes: impl IntoIterator<Item = ItemBox>) -> Self {
        let mut items: Vec<_> = boxes.into_iter().enumerate().collect();
        let mut nodes = Vec::with_capacity(items.len().div_ceil(LEAF_BOXES) * 2);
        if !items.is_empty() {
            add_node(&mut nodes, &mut items, 0);
        }
        Self { nodes, items }
    }

    /// Give each item whose box `probe` meets to `look`, the nearer parts of the tree first. `look`
    /// returns the farthest distance that is still of interest, and a box behind it is not visited.
    ///
    /// # Example
    /// `tree.visit(&probe, |item| Ok(nearest_hit_so_far(item)?))?;`
    pub(crate) fn visit(
        &self,
        probe: &BoxProbe,
        mut look: impl FnMut(usize) -> Result<f64, String>,
    ) -> Result<(), String> {
        let mut farthest = probe.span[1];
        let mut open = Vec::new();
        self.open(0, probe, &mut open);
        while let Some((enter, place)) = open.pop() {
            if enter > farthest + probe.margin {
                continue;
            }
            match self.nodes[place].content {
                Content::Children { second } => {
                    self.open_both([place + 1, second], probe, &mut open)
                }
                Content::Items { first, end } => {
                    for (item, bounds) in &self.items[first..end] {
                        let enter = bounds.entry(probe);
                        if enter.is_some_and(|enter| enter <= farthest + probe.margin) {
                            farthest = farthest.min(look(*item)?);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn open(&self, place: usize, probe: &BoxProbe, open: &mut Vec<(f64, usize)>) {
        let enter = self
            .nodes
            .get(place)
            .and_then(|node| node.bounds.entry(probe));
        open.extend(enter.map(|enter| (enter, place)));
    }

    /// The last entry is visited first, thus the nearer child goes to the end.
    fn open_both(&self, children: [usize; 2], probe: &BoxProbe, open: &mut Vec<(f64, usize)>) {
        let start = open.len();
        for child in children {
            self.open(child, probe, open);
        }
        open[start..].sort_by(|a, b| b.0.total_cmp(&a.0));
    }
}

/// Divide the items at the middle of the longest side. `first` is the number of items before them.
fn add_node(nodes: &mut Vec<Node>, items: &mut [(usize, ItemBox)], first: usize) {
    let (place, bounds) = (nodes.len(), ItemBox::around(items));
    let end = first + items.len();
    let content = Content::Items { first, end };
    nodes.push(Node { bounds, content });
    if items.len() <= LEAF_BOXES {
        return;
    }
    let size = |axis: &usize| bounds.high[*axis] - bounds.low[*axis];
    let axis = (0..3)
        .max_by(|a, b| size(a).total_cmp(&size(b)))
        .unwrap_or(0);
    let half = items.len() / 2;
    items.select_nth_unstable_by(half, |(a, a_box), (b, b_box)| {
        let order = a_box.middle(axis).total_cmp(&b_box.middle(axis));
        order.then(a.cmp(b))
    });
    let (near, far) = items.split_at_mut(half);
    add_node(nodes, near, first);
    nodes[place].content = Content::Children {
        second: nodes.len(),
    };
    add_node(nodes, far, first + half);
}

#[cfg(test)]
#[path = "box_tree_tests.rs"]
mod tests;
