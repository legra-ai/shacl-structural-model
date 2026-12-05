//! Checked single and list forms of the Core `sh:nodeKind` parameter.

use std::fmt;

use crate::{LexicalRole, NamedOrList, NodeKind, StructuralModelError};

/// A node kind or a list of primitive node kinds.
///
/// SHACL 1.2 Core, Working Draft 4 December 2026, section 6.10.1.3 allows
/// composite kinds in the single form, but only IRI, blank node, literal and
/// triple term in a list. Construction and deserialization enforce that rule.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "NamedOrList<NodeKind>", into = "NamedOrList<NodeKind>")]
pub struct NodeKindParameter(NamedOrList<NodeKind>);

impl NodeKindParameter {
    /// Construct a single node-kind parameter, including a composite kind.
    #[must_use]
    pub const fn new(kind: NodeKind) -> Self {
        Self(NamedOrList::One(kind))
    }

    /// Construct a list parameter in declared order.
    ///
    /// # Errors
    /// Returns an error if any member is a composite kind.
    pub fn try_list(members: Vec<NodeKind>) -> Result<Self, StructuralModelError> {
        for kind in &members {
            if matches!(
                kind,
                NodeKind::BlankNodeOrIri | NodeKind::BlankNodeOrLiteral | NodeKind::IriOrLiteral
            ) {
                return Err(StructuralModelError::UnknownTerm {
                    lexical: kind.as_iri().to_owned(),
                    expected: LexicalRole::NodeKindListMember,
                });
            }
        }
        Ok(Self(NamedOrList::List(members)))
    }

    /// Iterate over the selected kinds in declared order.
    pub fn iter(&self) -> std::slice::Iter<'_, NodeKind> {
        self.0.iter()
    }

    /// Whether the parameter uses the list form.
    #[must_use]
    pub const fn is_list(&self) -> bool {
        self.0.is_list()
    }
}

impl From<NodeKind> for NodeKindParameter {
    fn from(kind: NodeKind) -> Self {
        Self::new(kind)
    }
}

impl TryFrom<NamedOrList<NodeKind>> for NodeKindParameter {
    type Error = StructuralModelError;

    fn try_from(value: NamedOrList<NodeKind>) -> Result<Self, Self::Error> {
        match value {
            NamedOrList::One(kind) => Ok(Self::new(kind)),
            NamedOrList::List(members) => Self::try_list(members),
        }
    }
}

impl From<NodeKindParameter> for NamedOrList<NodeKind> {
    fn from(parameter: NodeKindParameter) -> Self {
        parameter.0
    }
}

impl fmt::Display for NodeKindParameter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            NamedOrList::One(kind) => write!(formatter, "{kind:?}"),
            NamedOrList::List(kinds) => write!(formatter, "{kinds:?}"),
        }
    }
}

impl<'a> IntoIterator for &'a NodeKindParameter {
    type Item = &'a NodeKind;
    type IntoIter = std::slice::Iter<'a, NodeKind>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
