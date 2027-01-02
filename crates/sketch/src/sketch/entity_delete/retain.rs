// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::{Sketch2D, SketchEntityId};
use std::collections::BTreeSet;
impl Sketch2D {
    pub(in crate::sketch) fn retain_surviving_geometry(
        &mut self,
        retired: &BTreeSet<SketchEntityId>,
    ) {
        self.retain_surviving_patterns(retired);
        self.retain_surviving_curves(retired);
        self.retain_surviving_metadata(retired);
    }

    fn retain_surviving_patterns(&mut self, retired: &BTreeSet<SketchEntityId>) {
        self.pattern_offsets.retain(|offset| {
            self.pattern_point_links.iter().any(|link| {
                link.member == offset.member
                    && !retired.contains(&link.source)
                    && !retired.contains(&link.member)
            })
        });
        self.pattern_radius_links
            .retain(|link| !retired.contains(&link.source) && !retired.contains(&link.member));
        self.pattern_point_links
            .retain(|link| !retired.contains(&link.source) && !retired.contains(&link.member));
    }

    fn retain_surviving_curves(&mut self, retired: &BTreeSet<SketchEntityId>) {
        self.points.retain(|p| !retired.contains(&p.id));
        self.lines.retain(|l| !retired.contains(&l.id));
        self.circles.retain(|c| !retired.contains(&c.id));
        self.arcs.retain(|a| !retired.contains(&a.id));
        self.ellipses.retain(|e| !retired.contains(&e.id()));
        self.splines.retain(|s| !retired.contains(&s.id()));
        self.spline_handles
            .retain(|h| !retired.contains(&h.parent()) && !retired.contains(&h.end()));
        self.offset_splines.retain(|o| !retired.contains(&o.id()));
        self.texts.retain(|t| !retired.contains(&t.id));
        self.equation_curves.retain(|c| !retired.contains(&c.id));
    }

    fn retain_surviving_metadata(&mut self, retired: &BTreeSet<SketchEntityId>) {
        self.entity_order.retain(|id| !retired.contains(id));
        self.defining_points.retain(|id| !retired.contains(id));
        self.construction_curves.retain(|id| !retired.contains(id));
        self.retain_center_points(retired);
        self.centerlines.retain(|id| !retired.contains(id));
        self.entity_formats.retain(|id, _| !retired.contains(id));
    }
}
