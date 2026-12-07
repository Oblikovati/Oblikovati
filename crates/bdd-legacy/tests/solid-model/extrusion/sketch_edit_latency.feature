Feature: Unrelated sketch edits do not rebuild existing features

  Scenario: Editing an unused sketch after three boolean features stays fast without rebuilding solids
    Given a new part document is open for sketch-edit latency regression
    When the user builds the three-feature piston with cylinder, join, and cut
    And the user adds four lines to an unrelated sketch after each feature
    Then every unrelated sketch edit avoids rebuilding or remeshing existing solids
    And every unrelated sketch edit stays within the latency budget
