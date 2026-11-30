Feature: Long feature histories on one body stay healthy with bounded references

  Scenario: Fifty cuts on one cylinder succeed with stable face identity and bounded reference keys
    Given a new part document is open for long feature history regression
    When the user builds a cylinder and applies fifty cuts to the same body
    Then every feature in the long history is healthy
    And the modified base face keeps the same reference key across all fifty cuts
    And every reference key remains below the derived reference byte limit
