# ADR-0051: Rolled edges are a part of the one blend engine

Date: 2027-01-02. Status: Accepted.
Implementation evidence: #4405.

Boundary: Fillet Flange, Tube Flange, and Panel Gap.
Owner: `oblikovati-part`, in `surfacing::fillets_blends::edge_roll`.

## Context

Three surface tools roll the edge of a panel: a fillet against a temporary wall, a tube that starts at its contact
line, and the two sides of a gap. The surface fillet already had the ball, the section, and the fit of a surface
along a rail. It did not have a wall without a second surface, a contact that the user gives, or a result with more
than one surface. Three separate solvers would give three different answers for the same ball.

## Decision

1. One specification, `RolledEdgeSpec`, describes the three tools. A fillet flange is one side with a wall, a tube
   flange is one side with a contact, and a panel gap is two sides with walls that are the gap distance apart.
2. The parts of the blend engine stay the same. The spine is the curve on the panel. The section function is the one
   of the surface fillet. The ball comes from the ball solver of the surface fillet, and a tube has its ball at the contact. The
   fit along the curve is `section_along_rail`, which adds knots until the surface is in tolerance.
3. The ball is solved at each place from the geometry, and the solved contact gives the section, the trim line, and
   the flange. No part of the code calculates the contact a second time.
4. A section is at a right angle to the curve. Where a side of the panel is not, the contact of the last section can be
   past this side. The same surface goes on there for the contact, and the trim stops at the side.
5. Each surface (roll, flange, closeout, wall, trimmed panel) is a body of its own with a constant place in the order of
   the result. Thus a reference to a flange stays when the user adds a closeout.
6. An input is refused before geometry is made, with the value and the expected form. The panel uses the same ranges as
   the engine (`RollSize`).

## Alternatives

- **A separate engine for flanges:** rejected. The ball and the section would be there two times.
- **Make the wall a feature of its own and use the surface fillet on it:** rejected. The user would see a surface that
  is not a result, and an edit of the radius would change two features.
- **One body with all surfaces:** rejected. The user trims and joins the surfaces separately.

## Deleted

- No engine. Before this decision, the three tools had only names in the contract and general steps in the scenarios.

## Limits

- A sharp corner in the curve, the automatic trim along a part of a curve inside the panel, and the structure options of the contract are
  refused by name.
- The corner tools and the bridge fillet must use the same spine, section, and ball. They are not in this decision.
