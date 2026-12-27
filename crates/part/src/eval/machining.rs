// SPDX-License-Identifier: GPL-2.0-only
//! A copy of an evaluated part that an assembly feature machined (#4428).

use super::{
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
};
use crate::{
    feature::{FeatureId, sketch_prism::PrismBoolean},
    kernel::{
        BlendNamedTopology, NamedSolid, PrismResolution,
        overlap::{common_volume, diagonal, have_separate_bounds},
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::DomainError;

/// The features of an assembly get numbers above all features of a part, thus the name of a
/// machined face cannot be the name of a face that the part made.
const ASSEMBLY_FEATURE_BASE: u64 = 1 << 40;

/// Each solid of a tool has its own number, and a feature has fewer solids than this.
const TOOL_STRIDE: u64 = 1 << 12;

struct Machining {
    feature: u64,
    operation: PrismBoolean,
    tools: Vec<Shape>,
}

impl EvaluatedPart {
    /// Apply `operation` ("difference", "union", or "intersect") with the solids of `tool` to each
    /// solid of a copy of this part. `pose` is the row-major placement of the tool in the frame of
    /// this part, in cm. The faces that stay keep their names, and `feature`, the number of the
    /// assembly feature, names the new faces. A body that the tool does not reach stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let empty = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let identity = std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 });
    /// let refused = empty.machined(1, "difference", &empty, &identity);
    /// assert!(refused.err().unwrap().to_string().contains("solid"));
    /// ```
    pub fn machined(
        &self,
        feature: u64,
        operation: &str,
        tool: &Self,
        pose: &[f64; 16],
    ) -> Result<Self, DomainError> {
        let machining = prepare_machining(feature, operation, tool, pose)?;
        let bodies = self
            .evaluation()
            .map_bodies(|body| self.machine_if_solid(body, &machining))
            .map_err(|cause| eval_err("machining", cause))?;
        Ok(self.with_evaluation(bodies))
    }

    fn machine_if_solid(
        &self,
        body: &NamedSolid,
        machining: &Machining,
    ) -> Result<NamedSolid, String> {
        if body.is_surface() {
            Ok(body.clone())
        } else {
            self.machine_body(body, machining)
        }
    }

    fn machine_body(&self, body: &NamedSolid, machining: &Machining) -> Result<NamedSolid, String> {
        let target = body.native_shape(self.scope(), self.document_guid())?;
        let mut reaching = Vec::new();
        for (index, tool) in machining.tools.iter().enumerate() {
            if reaches(machining.operation, tool, target)? {
                reaching.push((index as u64, tool));
            }
        }
        if reaching.is_empty() {
            return Ok(body.clone());
        }
        self.run_boolean(&with_resolution(body, target)?, machining, reaching)
    }

    fn run_boolean(
        &self,
        body: &NamedSolid,
        machining: &Machining,
        reaching: Vec<(u64, &Shape)>,
    ) -> Result<NamedSolid, String> {
        let (scope, doc) = (self.scope(), self.document_guid());
        let (first, res) = (first_name(machining.feature), resolution(body));
        let mut tools = Vec::with_capacity(reaching.len());
        for (i, t) in reaching {
            let topo = self.machining_tool_topology(first, i, t, res)?;
            tools.push(topo.sweep_boolean_tool(scope, doc)?);
        }
        let label = format!("assembly {}", machining.operation);
        let cand = body.boolean_tools(scope, doc, tools, machining.operation, &label);
        let named = cand
            .map_err(|c| c.to_string())?
            .name_topology(scope, doc, FeatureId(first))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    fn machining_tool_topology(
        &self,
        first: u64,
        index: u64,
        tool: &Shape,
        res: Option<PrismResolution>,
    ) -> Result<BlendNamedTopology, String> {
        let id = FeatureId(first.saturating_add(index + 1));
        BlendNamedTopology::from_derived(self.scope(), self.document_guid(), id, tool.clone(), res)
    }
}

/// The number that names the results of an assembly feature.
pub(super) fn first_name(feature: u64) -> u64 {
    ASSEMBLY_FEATURE_BASE.saturating_add(feature.saturating_mul(TOOL_STRIDE))
}

fn resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

/// An imported body and a derived part have no resolution. They get the one that the policy of a
/// part gives for their size, and the Boolean operation refuses a body that is less exact.
pub(super) fn with_resolution(body: &NamedSolid, shape: &Shape) -> Result<NamedSolid, String> {
    let mut body = body.clone();
    if resolution(&body).is_none()
        && let NamedSolid::Derived(derived) = &mut body
    {
        derived.set_resolution(default_part_policy().for_size(diagonal(shape)?)?);
    }
    Ok(body)
}

fn prepare_machining(
    feature: u64,
    operation: &str,
    tool: &EvaluatedPart,
    pose: &[f64; 16],
) -> Result<Machining, DomainError> {
    let tools = tool.placed_solids(pose)?;
    if tools.is_empty() {
        return Err(eval_err(
            "machining tool",
            "one or more solid bodies, got 0",
        ));
    }
    Ok(Machining {
        feature,
        operation: boolean(operation)?,
        tools,
    })
}

fn boolean(operation: &str) -> Result<PrismBoolean, DomainError> {
    match operation {
        "difference" => Ok(PrismBoolean::Cut),
        "union" => Ok(PrismBoolean::Join),
        "intersect" => Ok(PrismBoolean::Intersect),
        other => Err(eval_err(
            format!("machining operation {other:?}"),
            "difference, union, or intersect",
        )),
    }
}

/// An intersection with a tool that is apart from the body would keep nothing, thus the Boolean
/// operation must see it and refuse it.
fn reaches(operation: PrismBoolean, tool: &Shape, target: &Shape) -> Result<bool, String> {
    match operation {
        PrismBoolean::Cut => Ok(common_volume(tool, target)?.is_some()),
        PrismBoolean::Join => Ok(!have_separate_bounds(tool, target)?),
        PrismBoolean::Intersect => Ok(true),
    }
}
