//! Python bindings for `rnix`, the Nix expression parser.
//!
//! Exposes enough of the rowan-based syntax tree to:
//!   * parse text into an AST,
//!   * walk and inspect the tree,
//!   * splice text back into the original source by node range,
//!   * re-serialize the tree to text.

use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;

use rnix::{Root, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken, TextRange};

fn kind_str(kind: SyntaxKind) -> String {
    format!("{:?}", kind)
}

fn range_to_tuple(r: TextRange) -> (u32, u32) {
    (r.start().into(), r.end().into())
}

/// Parse a `SyntaxKind` name (e.g. `"NODE_ATTR_SET"`), raising `ValueError`.
fn parse_kind(kind: &str) -> PyResult<SyntaxKind> {
    kind.parse::<SyntaxKind>()
        .map_err(|_| PyValueError::new_err(format!("unknown SyntaxKind: {kind:?}")))
}

/// First `NODE_ATTRPATH_VALUE` in `nodes` whose attrpath text equals `attrpath`.
fn entry_with_attrpath(
    nodes: impl Iterator<Item = SyntaxNode>,
    attrpath: &str,
) -> Option<SyntaxNode> {
    nodes
        .filter(|n| n.kind() == SyntaxKind::NODE_ATTRPATH_VALUE)
        .find(|entry| {
            entry
                .children()
                .find(|c| c.kind() == SyntaxKind::NODE_ATTRPATH)
                .is_some_and(|p| p.text().to_string() == attrpath)
        })
}

#[pyclass(name = "SyntaxNode", module = "pynix_parser", frozen, unsendable)]
#[derive(Clone)]
struct PySyntaxNode {
    inner: SyntaxNode,
}

#[pyclass(name = "SyntaxToken", module = "pynix_parser", frozen, unsendable)]
#[derive(Clone)]
struct PySyntaxToken {
    inner: SyntaxToken,
}

#[pyclass(name = "SyntaxElement", module = "pynix_parser", frozen, unsendable)]
#[derive(Clone)]
struct PySyntaxElement {
    inner: SyntaxElement,
}

#[pymethods]
impl PySyntaxNode {
    fn kind(&self) -> String {
        kind_str(self.inner.kind())
    }

    fn text(&self) -> String {
        self.inner.text().to_string()
    }

    fn text_range(&self) -> (u32, u32) {
        range_to_tuple(self.inner.text_range())
    }

    fn children(&self) -> Vec<PySyntaxNode> {
        self.inner
            .children()
            .map(|inner| PySyntaxNode { inner })
            .collect()
    }

    fn children_with_tokens(&self) -> Vec<PySyntaxElement> {
        self.inner
            .children_with_tokens()
            .map(|inner| PySyntaxElement { inner })
            .collect()
    }

    fn first_child(&self) -> Option<PySyntaxNode> {
        self.inner.first_child().map(|inner| PySyntaxNode { inner })
    }

    fn last_child(&self) -> Option<PySyntaxNode> {
        self.inner.last_child().map(|inner| PySyntaxNode { inner })
    }

    fn parent(&self) -> Option<PySyntaxNode> {
        self.inner.parent().map(|inner| PySyntaxNode { inner })
    }

    fn descendants(&self) -> Vec<PySyntaxNode> {
        self.inner
            .descendants()
            .map(|inner| PySyntaxNode { inner })
            .collect()
    }

    fn descendants_with_tokens(&self) -> Vec<PySyntaxElement> {
        self.inner
            .descendants_with_tokens()
            .map(|inner| PySyntaxElement { inner })
            .collect()
    }

    fn first_token(&self) -> Option<PySyntaxToken> {
        self.inner.first_token().map(|inner| PySyntaxToken { inner })
    }

    fn last_token(&self) -> Option<PySyntaxToken> {
        self.inner.last_token().map(|inner| PySyntaxToken { inner })
    }

    fn next_sibling(&self) -> Option<PySyntaxNode> {
        self.inner.next_sibling().map(|inner| PySyntaxNode { inner })
    }

    fn prev_sibling(&self) -> Option<PySyntaxNode> {
        self.inner.prev_sibling().map(|inner| PySyntaxNode { inner })
    }

    fn find_by_kind(&self, kind: &str) -> PyResult<Vec<PySyntaxNode>> {
        let target = parse_kind(kind)?;
        Ok(self
            .inner
            .descendants()
            .filter(|n| n.kind() == target)
            .map(|inner| PySyntaxNode { inner })
            .collect())
    }

    /// Direct children matching `kind`.
    fn find_children_by_kind(&self, kind: &str) -> PyResult<Vec<PySyntaxNode>> {
        let target = parse_kind(kind)?;
        Ok(self
            .inner
            .children()
            .filter(|n| n.kind() == target)
            .map(|inner| PySyntaxNode { inner })
            .collect())
    }

    /// First direct child matching `kind`; raises `ValueError` if there is none.
    fn find_first_child_by_kind(&self, kind: &str) -> PyResult<PySyntaxNode> {
        let target = parse_kind(kind)?;
        self.inner
            .children()
            .find(|n| n.kind() == target)
            .map(|inner| PySyntaxNode { inner })
            .ok_or_else(|| PyValueError::new_err(format!("no child of kind {kind:?}")))
    }

    /// Last direct child matching `kind`; raises `ValueError` if there is none.
    fn find_last_child_by_kind(&self, kind: &str) -> PyResult<PySyntaxNode> {
        let target = parse_kind(kind)?;
        self.inner
            .children()
            .filter(|n| n.kind() == target)
            .last()
            .map(|inner| PySyntaxNode { inner })
            .ok_or_else(|| PyValueError::new_err(format!("no child of kind {kind:?}")))
    }

    /// Direct-child `NODE_ATTRPATH_VALUE` entry whose attrpath equals `attrpath`;
    /// raises `ValueError` if there is none.
    fn find_child_by_attrpath(&self, attrpath: &str) -> PyResult<PySyntaxNode> {
        entry_with_attrpath(self.inner.children(), attrpath)
            .map(|inner| PySyntaxNode { inner })
            .ok_or_else(|| PyValueError::new_err(format!("no attribute named {attrpath:?}")))
    }

    /// First descendant `NODE_ATTRPATH_VALUE` entry whose attrpath equals
    /// `attrpath`; raises `ValueError` if there is none.
    fn find_first_descendant_by_attrpath(&self, attrpath: &str) -> PyResult<PySyntaxNode> {
        entry_with_attrpath(self.inner.descendants(), attrpath)
            .map(|inner| PySyntaxNode { inner })
            .ok_or_else(|| PyValueError::new_err(format!("no attribute named {attrpath:?}")))
    }

    fn __repr__(&self) -> String {
        let (s, e) = range_to_tuple(self.inner.text_range());
        format!("SyntaxNode({}@{}..{})", kind_str(self.inner.kind()), s, e)
    }

    fn __str__(&self) -> String {
        self.text()
    }
}

#[pymethods]
impl PySyntaxToken {
    fn kind(&self) -> String {
        kind_str(self.inner.kind())
    }

    fn text(&self) -> String {
        self.inner.text().to_string()
    }

    fn text_range(&self) -> (u32, u32) {
        range_to_tuple(self.inner.text_range())
    }

    fn parent(&self) -> Option<PySyntaxNode> {
        self.inner.parent().map(|inner| PySyntaxNode { inner })
    }

    fn __repr__(&self) -> String {
        let (s, e) = range_to_tuple(self.inner.text_range());
        format!(
            "SyntaxToken({}@{}..{} {:?})",
            kind_str(self.inner.kind()),
            s,
            e,
            self.inner.text()
        )
    }

    fn __str__(&self) -> String {
        self.text()
    }
}

#[pymethods]
impl PySyntaxElement {
    fn kind(&self) -> String {
        kind_str(self.inner.kind())
    }

    fn text(&self) -> String {
        match &self.inner {
            SyntaxElement::Node(n) => n.text().to_string(),
            SyntaxElement::Token(t) => t.text().to_string(),
        }
    }

    fn text_range(&self) -> (u32, u32) {
        range_to_tuple(self.inner.text_range())
    }

    fn is_node(&self) -> bool {
        matches!(self.inner, SyntaxElement::Node(_))
    }

    fn is_token(&self) -> bool {
        matches!(self.inner, SyntaxElement::Token(_))
    }

    fn as_node(&self) -> Option<PySyntaxNode> {
        match &self.inner {
            SyntaxElement::Node(n) => Some(PySyntaxNode { inner: n.clone() }),
            _ => None,
        }
    }

    fn as_token(&self) -> Option<PySyntaxToken> {
        match &self.inner {
            SyntaxElement::Token(t) => Some(PySyntaxToken { inner: t.clone() }),
            _ => None,
        }
    }

    fn __repr__(&self) -> String {
        let (s, e) = range_to_tuple(self.inner.text_range());
        let tag = if self.is_node() { "Node" } else { "Token" };
        format!("SyntaxElement::{}({}@{}..{})", tag, kind_str(self.inner.kind()), s, e)
    }

    fn __str__(&self) -> String {
        self.text()
    }
}

/// Parse a Nix expression into its root `SyntaxNode`.
///
/// Raises `ValueError` if the input contains any parse errors, so callers
/// always receive a tree that is known to be well-formed.
#[pyfunction]
fn parse(text: &str) -> PyResult<PySyntaxNode> {
    let parsed = Root::parse(text);
    let errors = parsed.errors();
    if !errors.is_empty() {
        let joined = errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        return Err(PyValueError::new_err(joined));
    }
    Ok(PySyntaxNode { inner: parsed.syntax() })
}

/// Splice `replacement` into `text` over the byte range `[start, end)`.
///
/// Designed to be paired with `SyntaxNode.text_range()` to perform
/// AST-driven edits without owning a mutable tree.
#[pyfunction]
fn replace_range(text: &str, start: usize, end: usize, replacement: &str) -> PyResult<String> {
    if start > end {
        return Err(PyValueError::new_err("start > end"));
    }
    if end > text.len() {
        return Err(PyIndexError::new_err("end out of bounds"));
    }
    if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return Err(PyValueError::new_err("range not on a char boundary"));
    }
    let mut out = String::with_capacity(text.len() - (end - start) + replacement.len());
    out.push_str(&text[..start]);
    out.push_str(replacement);
    out.push_str(&text[end..]);
    Ok(out)
}

#[pymodule]
fn pynix_parser(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySyntaxNode>()?;
    m.add_class::<PySyntaxToken>()?;
    m.add_class::<PySyntaxElement>()?;
    m.add_function(wrap_pyfunction!(parse, m)?)?;
    m.add_function(wrap_pyfunction!(replace_range, m)?)?;
    Ok(())
}
