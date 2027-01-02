// SPDX-License-Identifier: GPL-2.0-only
//! The triangles of a sheet, grouped by their common sides in the order of the kernel tool that the
//! sewing uses (`Quilt`). The names of the triangles in saved parts come from this order. The kernel
//! tool reads the complete shell at each join, which took 43 s for 200,000 triangles (#4405).

/// The triangles of one shell.
pub(super) struct Group {
    pub(super) members: Vec<usize>,
    /// The number of sides with one triangle.
    pub(super) open_sides: usize,
}

struct Grouping {
    groups: Vec<Group>,
    /// The group that each group is now a part of.
    joined_to: Vec<usize>,
    /// The group with the open side.
    open: Vec<Option<usize>>,
}

/// Group the triangles. `sides` has the three sides of each triangle, below `side_count`, and a side
/// has two triangles at most.
///
/// # Example
/// `assert_eq!(groups_of(&[[0, 1, 2], [2, 3, 4]], 5).len(), 1);`
pub(super) fn groups_of(sides: &[[usize; 3]], side_count: usize) -> Vec<Group> {
    let mut grouping = Grouping {
        groups: Vec::new(),
        joined_to: Vec::new(),
        open: vec![None; side_count],
    };
    for (facet, sides) in sides.iter().enumerate() {
        grouping.add(facet, sides);
    }
    let mut groups = grouping.groups;
    groups.retain(|group| !group.members.is_empty());
    groups
}

impl Grouping {
    /// The triangle goes to the group of its first open side, or it starts a group. Then the groups
    /// at its other open sides join that group.
    fn add(&mut self, facet: usize, sides: &[usize; 3]) {
        let first = sides.iter().find_map(|side| self.open[*side]);
        let group = match first {
            Some(group) => self.current(group),
            None => self.start(),
        };
        self.groups[group].members.push(facet);
        for side in sides {
            let Some(other) = self.open[*side].take() else {
                self.open[*side] = Some(group);
                self.groups[group].open_sides += 1;
                continue;
            };
            self.join(self.current(other), group);
            self.groups[group].open_sides -= 1;
        }
    }

    fn start(&mut self) -> usize {
        self.groups.push(Group {
            members: Vec::new(),
            open_sides: 0,
        });
        self.joined_to.push(self.joined_to.len());
        self.joined_to.len() - 1
    }

    fn current(&self, mut group: usize) -> usize {
        while self.joined_to[group] != group {
            group = self.joined_to[group];
        }
        group
    }

    fn join(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let members = std::mem::take(&mut self.groups[from].members);
        self.groups[to].members.extend(members);
        self.groups[to].open_sides += std::mem::take(&mut self.groups[from].open_sides);
        self.joined_to[from] = to;
    }
}
