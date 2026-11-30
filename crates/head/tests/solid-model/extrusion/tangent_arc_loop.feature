Feature: Extrude a constrained tangent-arc and line loop

  Scenario: Extrude a fully constrained closed loop of two lines, four corner arcs, and two large arcs
    Given a new part document is open for tangent-arc loop extrusion
    When the user authors the constrained tangent-arc and line loop on the XY plane
    Then the sketch is fully constrained with zero degrees of freedom and zero redundancies
    When the user extrudes the tangent-arc loop profile by 55 mm
    Then the extrusion feature is created from an 8-curve closed profile
