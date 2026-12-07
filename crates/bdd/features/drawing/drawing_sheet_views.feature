Feature: Engineering Drawing Sheets, Views, and Annotations
  Black-box verification of authoring a part, saving it, linking a drawing document
  to that model reference, adding sheets, base views, and annotations over oblikovati-api.

  Scenario: Create a drawing linked to an authored part with sheet, base view, and note
    Given Oblikovati is launched
    And a new part document named "BracketSource"
    When I create a 2D sketch on the xy plane
    And I draw a closed 20.0 by 10.0 mm rectangle in the active sketch
    And I extrude the active sketch by "12 mm"
    And I save the active document as "bracket_source.opd"
    And I create a new drawing document named "BracketDrawing"
    And I link the drawing model reference to the saved document
    And I add a drawing sheet named "DetailSheet" of size a3
    And I add a front base drawing view named "FrontView"
    And I add a drawing note saying "ALL FILLETS R2"
    Then the drawing has at least 2 sheets
    And the drawing has at least 1 views
    And the drawing has at least 1 annotations
    And no synthetic input provenance was recorded
