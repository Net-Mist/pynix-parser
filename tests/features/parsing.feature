Feature: Parsing Nix expressions
  pynix_parser turns Nix source text into a lossless syntax tree, lets callers
  walk the tree, and splices text back by range. Parsing rejects malformed
  input up front, so a Parse always wraps a well-formed tree.

  These scenarios exercise three sources: a well-formed one, a malformed one,
  and a well-formed one that carries line and block comments.

  Scenario: A correct source parses and round-trips
    Given the correct source
    When I parse it
    Then the root node has kind "NODE_ROOT"
    And the serialized text equals the source

  Scenario: A correct source exposes its attribute set
    Given the correct source
    When I parse it
    Then the tree contains exactly 1 "NODE_ATTR_SET" node
    And the attribute set has 3 "NODE_ATTRPATH_VALUE" entries
    And the attribute names in order are "name, version, deps"
    And find_by_kind "NODE_LIST" returns 1 node whose text is '[ "a" "b" "c" ]'

  Scenario: A complex let-in source with nesting parses and exposes its structure
    Given the complex source
    When I parse it
    Then the root node has kind "NODE_ROOT"
    And the serialized text equals the source
    And the tree contains exactly 1 "NODE_LET_IN" node
    And the tree contains exactly 2 "NODE_ATTR_SET" node
    And the tree contains exactly 6 "NODE_ATTRPATH_VALUE" node
    And the attribute names in order are "version, name, version, deps, subset, version"

  Scenario: Appending a new attribute block rewrites the complex source
    Given the complex source
    When I parse it
    And I append a second subset block to the attribute set
    Then the rewritten text equals the changed complex source
    And the rewritten text parses successfully

  Scenario: Locating entries with the child and attrpath helpers
    Given the complex source
    When I parse it
    Then find_first_descendant_by_attrpath "subset" returns a "NODE_ATTRPATH_VALUE" node
    And find_child_by_attrpath "name" on the root raises ValueError
    And find_first_child_by_kind "NODE_ATTR_SET" on the root raises ValueError

  Scenario: Rewriting a value via its text range
    Given the correct source
    When I parse it
    And I replace the value of "version" with '"2.0"'
    Then the rewritten text contains 'version = "2.0";'
    And the rewritten text does not contain '"1.0"'
    And the rewritten text parses successfully

  Scenario: An incorrect source is rejected at parse time
    Given the incorrect source
    When I try to parse it
    Then parsing raises ValueError

  Scenario: A commented source round-trips losslessly
    Given the commented source
    When I parse it
    Then the serialized text equals the source
    And the tree contains a "TOKEN_COMMENT" token
    And reassembling all tokens reproduces the source

  Scenario: find_by_kind rejects an unknown kind
    Given the correct source
    When I parse it
    Then find_by_kind "NOT_A_KIND" raises ValueError

  Scenario Outline: replace_range validates its range
    When I call replace_range on "abc" over [<start>, <end>]
    Then it raises <error>

    Examples:
      | start | end | error      |
      | 2     | 1   | ValueError |
      | 0     | 99  | IndexError |
