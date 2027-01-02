// SPDX-License-Identifier: GPL-2.0-only
//! A tree of boxes: it finds the items near a line, near a place, or in a box without a look at each
//! item (#4482).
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

/// An item with its number.
type BoxItem = (usize, ItemBox);

/// The distance to an item, and its number.
type NearItem = (f64, usize);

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
    items: Vec<BoxItem>,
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

    /// The distance from `at` to the box, which is zero in it.
    fn gap(&self, at: Vec3) -> f64 {
        let part = |axis: usize| (self.low[axis] - at[axis]).max(at[axis] - self.high[axis]);
        let parts: Vec3 = std::array::from_fn(|axis| part(axis).max(0.0));
        parts.iter().map(|part| part * part).sum::<f64>().sqrt()
    }

    fn touches(&self, other: &Self) -> bool {
        (0..3).all(|axis| self.low[axis] <= other.high[axis] && other.low[axis] <= self.high[axis])
    }

    fn longest_axis(&self) -> usize {
        let size = |axis: &usize| self.high[*axis] - self.low[*axis];
        let longest = (0..3).max_by(|a, b| size(a).total_cmp(&size(b)));
        longest.unwrap_or(0)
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

    /// The distance from `at` to the nearest item, and its number. `gap` gives the distance to an item,
    /// which is not less than the distance to its box. From two at one distance it is the first one.
    ///
    /// # Example
    /// `let (gap, triangle) = tree.nearest(at, |item| distance_to(item, at))?;`
    pub(crate) fn nearest(&self, at: Vec3, mut gap: impl FnMut(usize) -> f64) -> Option<NearItem> {
        let mut nearest = (f64::INFINITY, usize::MAX);
        let mut open = vec![(self.nodes.first()?.bounds.gap(at), 0)];
        while let Some((low, place)) = open.pop() {
            match self.nodes[place].content {
                _ if low > nearest.0 => {}
                Content::Children { second } => {
                    open.extend(self.far_and_near([place + 1, second], at));
                }
                Content::Items { first, end } => {
                    let items = self.items[first..end].iter();
                    nearest = items.map(|it| (gap(it.0), it.0)).fold(nearest, nearer);
                }
            }
        }
        (nearest.1 != usize::MAX).then_some(nearest)
    }

    /// Two nodes with their distances from `at`, the nearer one at the end, which is visited first.
    fn far_and_near(&self, places: [usize; 2], at: Vec3) -> [NearItem; 2] {
        let [one, other] = places.map(|place| (self.nodes[place].bounds.gap(at), place));
        if one.0 <= other.0 {
            [other, one]
        } else {
            [one, other]
        }
    }

    /// The numbers of the items whose box touches `bounds`, in their order.
    ///
    /// # Example
    /// `let near = tree.touching(&bounds_of(&places));`
    pub(crate) fn touching(&self, bounds: &ItemBox) -> Vec<usize> {
        let (mut found, mut open) = (Vec::new(), vec![0]);
        while let Some(place) = open.pop() {
            let node = self.nodes.get(place);
            match node
                .filter(|node| node.bounds.touches(bounds))
                .map(|node| &node.content)
            {
                None => {}
                Some(Content::Children { second }) => open.extend([*second, place + 1]),
                Some(Content::Items { first, end }) => {
                    let items = self.items[*first..*end].iter();
                    found.extend(items.filter(|it| it.1.touches(bounds)).map(|it| it.0));
                }
            }
        }
        found.sort_unstable();
        found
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
        let mut open = Vec::from_iter(self.opened(0, probe));
        while let Some((enter, place)) = open.pop() {
            match self.nodes[place].content {
                _ if enter > farthest + probe.margin => {}
                Content::Children { second } => self.open_both(place, second, probe, &mut open),
                Content::Items { first, end } => {
                    farthest = self.look_at(first..end, probe, farthest, &mut look)?;
                }
            }
        }
        Ok(())
    }

    /// Give the items of an end node to `look`. The answer is the new farthest distance.
    fn look_at(
        &self,
        items: std::ops::Range<usize>,
        probe: &BoxProbe,
        mut farthest: f64,
        look: &mut impl FnMut(usize) -> Result<f64, String>,
    ) -> Result<f64, String> {
        for (item, bounds) in &self.items[items] {
            let enter = bounds.entry(probe);
            if enter.is_some_and(|enter| enter <= farthest + probe.margin) {
                farthest = farthest.min(look(*item)?);
            }
        }
        Ok(farthest)
    }

    /// How far along a line with a unit direction the last corner of the boxes is, or nothing in an
    /// empty tree.
    ///
    /// # Example
    /// `let end = tree.farthest_reach([eye, view])?;`
    pub(crate) fn farthest_reach(
        &self,
        [point, direction]: [Vec3; 2],
    ) -> Result<Option<f64>, String> {
        let Some(ItemBox { low, high }) = self.nodes.first().map(|root| root.bounds) else {
            return Ok(None);
        };
        let far = |axis: usize| {
            let corners = [low[axis], high[axis]].map(|at| (at - point[axis]) * direction[axis]);
            corners[0].max(corners[1])
        };
        let reach: f64 = (0..3).map(far).sum();
        match reach.is_finite() {
            true => Ok(Some(reach)),
            false => Err(format!("boxes {low:?} to {high:?}: expected finite limits")),
        }
    }

    fn opened(&self, place: usize, probe: &BoxProbe) -> Option<(f64, usize)> {
        let enter = self.nodes.get(place)?.bounds.entry(probe)?;
        Some((enter, place))
    }

    /// Open the two children of `parent`. The last entry is visited first, thus the nearer child
    /// goes to the end.
    fn open_both(
        &self,
        parent: usize,
        second: usize,
        probe: &BoxProbe,
        open: &mut Vec<(f64, usize)>,
    ) {
        let start = open.len();
        open.extend(self.opened(parent + 1, probe));
        open.extend(self.opened(second, probe));
        open[start..].sort_by(|a, b| b.0.total_cmp(&a.0));
    }
}

fn nearer(one: NearItem, other: NearItem) -> NearItem {
    if other < one { other } else { one }
}

/// Divide the items at the middle of the longest side. `first` is the number of items before them.
fn add_node(nodes: &mut Vec<Node>, items: &mut [BoxItem], first: usize) {
    let (place, bounds) = (nodes.len(), ItemBox::around(items));
    let end = first + items.len();
    let content = Content::Items { first, end };
    nodes.push(Node { bounds, content });
    if items.len() <= LEAF_BOXES {
        return;
    }
    let axis = bounds.longest_axis();
    let half = items.len() / 2;
    let (near, far) = divide(items, half, axis);
    add_node(nodes, near, first);
    nodes[place].content = Content::Children {
        second: nodes.len(),
    };
    add_node(nodes, far, first + half);
}

fn divide(items: &mut [BoxItem], half: usize, axis: usize) -> (&mut [BoxItem], &mut [BoxItem]) {
    items.select_nth_unstable_by(half, |(a, a_box), (b, b_box)| {
        let order = a_box.middle(axis).total_cmp(&b_box.middle(axis));
        order.then(a.cmp(b))
    });
    items.split_at_mut(half)
}

#[cfg(test)]
#[path = "box_tree_tests.rs"]
mod tests;
