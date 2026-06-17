"""pytest-bdd suite for pynix_parser.

Step definitions for ``features/parsing.feature``. Scenarios run against three
sources -- a well-formed one, a malformed one, and a well-formed one carrying
comments -- mirroring the Rust tests in ``src/lib.rs``.
"""

from dataclasses import dataclass

import pytest
from pytest_bdd import given, parsers, scenarios, then, when

import pynix_parser as nix

scenarios("features/parsing.feature")


@dataclass
class Context:
    """State shared across the steps of a single scenario."""

    src: str = ""
    rewritten: str = ""
    exc: BaseException | None = None
    _root: nix.SyntaxNode | None = None

    @property
    def root(self) -> nix.SyntaxNode:
        """The parsed root node; only valid after a parse step has run."""
        assert self._root is not None, "the parse step has not run yet"
        return self._root

    @root.setter
    def root(self, node: nix.SyntaxNode) -> None:
        self._root = node


SRC_CORRECT = """\
{
  name = "hello";
  version = "1.0";
  deps = [ "a" "b" "c" ];
}
"""

SRC_CORRECT_COMPLEX = """\
let 
  version = "1.0";
in
{
  name = "hello";
  version = version;
  deps = [ "a" "b" "c" ];

  subset = {
    version = version;
  };
}
"""

SRC_CORRECT_COMPLEX_CHANGED = """\
let 
  version = "1.0";
in
{
  name = "hello";
  version = version;
  deps = [ "a" "b" "c" ];

  subset = {
    version = version;
  };

  subset2 = {
    version = version;
  };
}
"""


# Single line, no trailing newline -- a plain string keeps that explicit.
SRC_INCORRECT = "{ name = ;"

SRC_COMMENTED = """\
{
  # the package name
  name = "hello"; # inline
  /* a block comment */
  version = "1.0";
}
"""

# A new attribute block to be appended to the top-level attribute set.
SUBSET2_BLOCK = """

  subset2 = {
    version = version;
  };"""


@pytest.fixture
def context() -> Context:
    """Fresh, mutable state for a single scenario."""
    return Context()


def _value_string_node(root: nix.SyntaxNode, name: str) -> nix.SyntaxNode:
    entry = root.find_first_descendant_by_attrpath(name)
    return entry.find_first_child_by_kind("NODE_STRING")


@given("the correct source")
def _correct(context: Context) -> None:
    context.src = SRC_CORRECT


@given("the incorrect source")
def _incorrect(context: Context) -> None:
    context.src = SRC_INCORRECT


@given("the commented source")
def _commented(context: Context) -> None:
    context.src = SRC_COMMENTED


@given("the complex source")
def _complex(context: Context) -> None:
    context.src = SRC_CORRECT_COMPLEX


@when("I parse it")
def _parse_it(context: Context) -> None:
    context.root = nix.parse(context.src)


@when("I try to parse it")
def _try_parse_it(context: Context) -> None:
    try:
        context.root = nix.parse(context.src)
        context.exc = None
    except Exception as exc:  # noqa: BLE001 - we assert on the type below
        context.exc = exc


@when(parsers.parse("I replace the value of \"{name}\" with '{replacement}'"))
def _replace_value(context: Context, name: str, replacement: str) -> None:
    value = _value_string_node(context.root, name)
    start, end = value.text_range()
    context.rewritten = nix.replace_range(context.src, start, end, replacement)


@when("I append a second subset block to the attribute set")
def _append_block(context: Context) -> None:
    # The attr set sits inside `let ... in`, so find it among descendants.
    attr_set = context.root.find_by_kind("NODE_ATTR_SET")[0]
    # The last *direct* entry is the top-level `subset`, not the `version`
    # nested inside it. Its node spans through the trailing ";".
    last_entry = attr_set.find_last_child_by_kind("NODE_ATTRPATH_VALUE")
    _, end = last_entry.text_range()
    context.rewritten = nix.replace_range(context.src, end, end, SUBSET2_BLOCK)


@when(parsers.parse('I call replace_range on "{text}" over [{start:d}, {end:d}]'))
def _call_replace_range(context: Context, text: str, start: int, end: int) -> None:
    try:
        nix.replace_range(text, start, end, "x")
        context.exc = None
    except Exception as exc:  # noqa: BLE001 - we assert on the type below
        context.exc = exc


@then(parsers.parse("parsing raises {exc_name}"))
def _parsing_raises(context: Context, exc_name: str) -> None:
    exc = context.exc
    assert exc is not None, "expected parsing to raise"
    assert type(exc).__name__ == exc_name, f"got {type(exc).__name__}"


@then(parsers.parse('the root node has kind "{kind}"'))
def _root_kind(context: Context, kind: str) -> None:
    assert context.root.kind() == kind


@then("the serialized text equals the source")
def _serialized_equals(context: Context) -> None:
    assert context.root.text() == context.src


@then(parsers.parse('the tree contains exactly {count:d} "{kind}" node'))
def _count_nodes(context: Context, count: int, kind: str) -> None:
    nodes = context.root.find_by_kind(kind)
    assert len(nodes) == count


@then(parsers.parse('the attribute set has {count:d} "{kind}" entries'))
def _attr_entries(context: Context, count: int, kind: str) -> None:
    attr_set = context.root.find_by_kind("NODE_ATTR_SET")[0]
    assert len(attr_set.find_children_by_kind(kind)) == count


@then(parsers.parse('the attribute names in order are "{names}"'))
def _attr_names(context: Context, names: str) -> None:
    expected = [s.strip() for s in names.split(",")]
    got: list[str] = []
    for entry in context.root.find_by_kind("NODE_ATTRPATH_VALUE"):
        path = entry.find_first_child_by_kind("NODE_ATTRPATH")
        got.append(path.text())
    assert got == expected


@then(
    parsers.parse(
        "find_by_kind \"{kind}\" returns {count:d} node whose text is '{text}'"
    )
)
def _find_by_kind_text(context: Context, kind: str, count: int, text: str) -> None:
    nodes = context.root.find_by_kind(kind)
    assert len(nodes) == count
    assert nodes[0].text() == text


@then(parsers.parse('find_by_kind "{kind}" raises ValueError'))
def _find_by_kind_raises(context: Context, kind: str) -> None:
    with pytest.raises(ValueError):
        context.root.find_by_kind(kind)


@then(parsers.parse('find_first_descendant_by_attrpath "{name}" returns a "{kind}" node'))
def _fda_returns(context: Context, name: str, kind: str) -> None:
    assert context.root.find_first_descendant_by_attrpath(name).kind() == kind


@then(parsers.parse('find_child_by_attrpath "{name}" on the root raises ValueError'))
def _fca_raises(context: Context, name: str) -> None:
    with pytest.raises(ValueError):
        context.root.find_child_by_attrpath(name)


@then(parsers.parse('find_first_child_by_kind "{kind}" on the root raises ValueError'))
def _ffc_raises(context: Context, kind: str) -> None:
    with pytest.raises(ValueError):
        context.root.find_first_child_by_kind(kind)


@then(parsers.parse("the rewritten text contains '{needle}'"))
def _rewritten_contains(context: Context, needle: str) -> None:
    assert needle in context.rewritten


@then(parsers.parse("the rewritten text does not contain '{needle}'"))
def _rewritten_not_contains(context: Context, needle: str) -> None:
    assert needle not in context.rewritten


@then("the rewritten text parses successfully")
def _rewritten_parses(context: Context) -> None:
    # Raises if the edit produced malformed Nix.
    assert isinstance(nix.parse(context.rewritten), nix.SyntaxNode)


@then("the rewritten text equals the changed complex source")
def _rewritten_equals_changed(context: Context) -> None:
    assert context.rewritten == SRC_CORRECT_COMPLEX_CHANGED


@then(parsers.parse('the tree contains a "{kind}" token'))
def _contains_token(context: Context, kind: str) -> None:
    elements = context.root.descendants_with_tokens()
    assert any(e.is_token() and e.kind() == kind for e in elements)


@then("reassembling all tokens reproduces the source")
def _reassemble_tokens(context: Context) -> None:
    elements = context.root.descendants_with_tokens()
    tokens = [e for e in elements if e.is_token()]
    assert "".join(e.text() for e in tokens) == context.src


@then(parsers.parse("it raises {exc_name}"))
def _it_raises(context: Context, exc_name: str) -> None:
    exc = context.exc
    assert exc is not None, "expected an exception"
    assert type(exc).__name__ == exc_name, f"got {type(exc).__name__}"
