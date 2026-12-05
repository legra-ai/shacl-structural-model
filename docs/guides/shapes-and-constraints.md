---
title: Shapes and constraints
permalink: /shapes-and-constraints/
nav_order: 2
grapharch:
  subject: urn:shacl-structural-model:guide:shapes-and-constraints
---

# Shapes and constraints

Shapes retain their identifiers and references as caller-owned RDF values.
Both `NodeShape` and `PropertyShape` carry targets, components, conditions,
deactivation, severity, messages, annotations, ordering and rule declarations.
A property shape also carries `path`, optional `path_node`, names, descriptions,
value/default expressions and a property-group reference.

## Core constraint families

`Component` represents class, datatype and node-kind checks; count, length,
pattern, language and range parameters; logical and referenced-shape constraints;
property-pair constraints; closed shapes; and membership constraints. Integer
counts and lengths use the independent `Count` type rather than a machine-sized
integer assumption. Patterns and flags also have independent representation types.

## Type parameter alternatives

`Component::Class` and `Component::Datatype` retain either a single named value
or a list through `NamedOrList<Named>`. Members of one list are alternatives;
separate class component declarations remain conjunctive. `NodeKindParameter`
retains the same single/list distinction and checks that lists contain only the
four primitive kinds, including `TripleTerm`. Composite node kinds remain valid
only in the single form. Checked JSON and binary deserialization apply the same
restriction as `try_list`. These declarations follow the
[4 December 2026 Core draft, sections 6.10.1.1–3](https://www.w3.org/TR/2026/WD-shacl12-core-20261204/#core-components-value-type).

Property-pair parameters such as `sh:equals` and `sh:disjoint` already carry
`ShaclPath<Named>`; their list syntax describes a sequence path rather than a set
of alternative named values. Loading and executing all these forms belongs to
the consumer.


```rust
use iri_rfc3987::Iri;
use shacl_structural_model::{Component, NamedOrList, NodeKind, NodeKindParameter};

let datatype: Component<&str, u64, &str, &str, Iri<&str>> =
    Component::Datatype(NamedOrList::List(vec![Iri::parse("https://example.org/Text").unwrap(), Iri::parse("https://example.org/Label").unwrap()]));
assert_eq!(datatype.display_value(), "(Text, Label)");
let kinds = NodeKindParameter::try_list(vec![NodeKind::Iri, NodeKind::Literal]).unwrap();
assert!(kinds.is_list());
assert!(NodeKindParameter::try_list(vec![NodeKind::IriOrLiteral]).is_err());
```

## Property paths and targets

`ShaclPath<Named>` represents predicates, sequences, alternatives, inverse paths,
and zero-or-more, one-or-more and zero-or-one repetition. `path_node` optionally
retains the source root for result identity. Display helpers produce readable
labels, not RDF or SPARQL serialization.

`Target` represents explicit class/predicate targets, node expressions, implicit
class targets with `ClassDeclaration`, where targets, SPARQL targets and custom
targets. `ExplicitShapeTarget` is a separate data-graph record for `sh:shape`.
The consumer computes focus nodes; targets do not execute during construction.

## Conditional shapes

`NodeShape::conditions` and `PropertyShape::conditions` retain `sh:condition`
shape references from [SHACL 1.2 Core, Working Draft 26 November 2026,
section 3.1.7](https://www.w3.org/TR/2026/WD-shacl12-core-20261126/#condition).
Both constructors start with no conditions; `with_condition` appends a reference
without requiring traits on caller-owned terms. References retain IRI or blank
node identities through JSON and Postcard. The consumer checks conditions
against the focus node, including on property shapes; this model does not
execute them. The reference is a declaration, not the outcome of checking a condition.


## Selected SHACL 1.2 Core declarations

The following declarations carry their dated specification references. Their
presence in the model does not certify an implementation of the corresponding
validator or a complete SHACL 1.2 processor.

| Declaration | Model | Draft section |
| --- | --- | --- |
| `sh:Debug`, `sh:Trace` severities | `Severity::Debug`, `Severity::Trace` | [3.1.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#severity) |
| `sh:singleLine` (at risk) | `Component::SingleLine(bool)` | [6.10.4.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#SingleLineConstraintComponent) |
| `sh:memberShape` | `Component::MemberShape(Value)` | [6.10.5.1](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#MemberShapeConstraintComponent) |
| `sh:minListLength` | `Component::MinListLength(Count)` | [6.10.5.2](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#MinListLengthConstraintComponent) |
| `sh:maxListLength` | `Component::MaxListLength(Count)` | [6.10.5.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#MaxListLengthConstraintComponent) |
| `sh:uniqueMembers` | `Component::UniqueMembers(bool)` | [6.10.5.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#UniqueMembersConstraintComponent) |
| `sh:subsetOf` | `Component::SubsetOf(ShaclPath<Named>)` | [6.10.6.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#SubsetOfConstraintComponent) |
| `sh:someValue` | `Component::SomeValue(Value)` | [6.10.8.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#SomeValueConstraintComponent) |
| `sh:reifierShape`, `sh:reificationRequired` | `Component::ReifierShape { shape, reification_required }` | [6.10.8.5](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#ReifierShapeConstraintComponent) |
| `sh:closed sh:ByTypes` | `Component::Closed { closedness: Closedness::ByTypes, .. }` | [6.10.9.1](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#ClosedConstraintComponent) |
| `sh:rootClass` | `Component::RootClass(NamedOrList<Named>)` | [6.10.9.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#RootClassConstraintComponent) |
| `sh:uniqueValuesFor` | `Component::UniqueValuesFor(NamedOrList<Named>)` | [6.10.9.5](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#UniqueValuesForConstraintComponent) |
| `sh:targetNode` node expressions | `Target::Node(NodeExpression)` | [3.1.3.1](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#targetNode) |
| `sh:ShapeClass` implicit class targets | `Target::ImplicitClass { class, declaration: ClassDeclaration }` | [3.1.3.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#ShapeClass) |
| `sh:targetWhere` | `Target::Where(Value)` | [3.1.3.6](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#targetWhere) |
| `sh:shape` explicit shape targets | `ExplicitShapeTarget { node, shape }` (a data-graph record) | [3.1.3.7](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#x3-1-3-7-explicit-shape-targets-sh-shape) |
| `sh:values`, `sh:defaultValue` | `PropertyShape::values`, `PropertyShape::default_value` (`Option<NodeExpression>`) | [5](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#x5-node-expressions), [6.9.4.2](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#x6-9-4-2-value-nodes-of-property-shapes) |
| `sh:deactivated` node expressions | `NodeShape`/`PropertyShape::deactivated` (`Option<NodeExpression>`) | [3.1.6](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#deactivated) |
| `sh:deactivated` reifiers on constraint triples | `ConstraintDeactivation { shape, parameter, value, deactivated }` | [3.1.6](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#deactivated) |
| `sh:deactivated` on SPARQL-based constraints | `SparqlConstraint::deactivated` (`Option<NodeExpression>`) | SPARQL [3.2](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261022/#sparql-constraints-syntax) |
| `sh:TripleTerm` node kind | `NodeKind::TripleTerm` | [6.10.1.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#NodeKindConstraintComponent) |

`SingleLine` preserves explicit `false`. `UniqueMembers(false)` relaxes
uniqueness while retaining the SHACL-list declaration. `Closedness` distinguishes
closed, open and by-types forms. An absent `reification_required` is `None`,
distinct from explicit `false`.

A Core `sh:targetNode`, `sh:defaultValue` or boolean deactivation constant uses
`NodeExpression::constant(term)`. The consumer checks source cardinality, term
roles, lists and references, then evaluates any supported expressions.
