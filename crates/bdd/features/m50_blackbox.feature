Feature: M50 Black-Box Application, Sketch, and Solid-Model Vertical Slice

  @application @sketch @solid-model
  Scenario: Build parametric part via public CLI Lua boundary and capture desktop PNG
    Given a clean black-box Oblikovati workspace
    When I run a black-box "solid-model" script creating a part with extrude, loft, and fillet
    And I capture a black-box desktop viewport PNG frame
    Then the evaluated part reports at least 2 solid bodies
    And the captured viewport frame is a valid PNG image
