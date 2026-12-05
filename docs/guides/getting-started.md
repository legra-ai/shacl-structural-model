---
title: Getting started
permalink: /getting-started/
nav_order: 1
grapharch:
  subject: urn:shacl-structural-model:guide:getting-started
---

# Getting started

Use this crate when a parser, editor, serializer, or execution adapter needs
SHACL declarations as Rust values. The model stores the declaration; your
application resolves references and decides what it can execute.

## Add the crate

```sh
cargo add shacl-structural-model
```

The crate is in alpha. Select the release tested with your application and its
other shared semantic-model dependencies. The default RDF values come from
`rdf-structural-model`, and named-only roles use checked `iri-rfc3987` IRIs.

## Build a person shape

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, Literal, LiteralFacets, LiteralMetadata, Term};
use shacl_structural_model::{Component, NodeShape, PropertyShape, ShaclPath, Target};

type Value = Term<&'static str>;
type Named = Iri<&'static str>;
type Shape = NodeShape<Value, Value, Value, Value, Named>;
type Property = PropertyShape<Value, Value, Value, Value, Named>;

let person = Iri::parse("https://example.org/Person").expect("valid IRI");
let name = Iri::parse("https://example.org/name").expect("valid IRI");
let scope = Iri::parse("urn:shapes:source").unwrap();
let integer = Iri::parse("http://www.w3.org/2001/XMLSchema#integer").unwrap();
let count = Literal::try_new("1", LiteralMetadata::new(integer, LiteralFacets::None)).unwrap();

let name_shape = Property::new(
    Term::BlankNode(BlankNodeId::try_new(scope, "nameShape").unwrap()),
    ShaclPath::Predicate(name),
)
.with_component(Component::MinCount(Term::literal(count)));

let person_shape = Shape::new(
    Term::iri(Iri::parse("https://example.org/PersonShape").expect("valid IRI")),
)
.with_target(Target::Class(person))
.with_property_shape(name_shape.id.clone());

assert_eq!(person_shape.property_count(), 1);
assert_eq!(name_shape.components[0].kind_name(), "minCount");
```


The aliases select borrowed text for both RDF values and the independent named
role. Setting only `NodeShape<Term<&str>>` leaves `Named` at its owned
`Iri<String>` default. Here the literal text, datatype, scope, label and named
IRIs all borrow static source bytes. `Iri::parse` validates at runtime; static
text does not imply compile-time validation. Shape vectors still allocate.
See [Values and identity](values-and-identity.md#borrowed-text-and-lifetimes)
for runtime borrowing and the owned defaults.

## Read the declaration

`NodeShape` identifies the shape and carries its targets, constraints, property
references, conditions, annotations and rules. `PropertyShape` adds a required
path. The example links the two shapes by identity; the model does not put them
in a global schema or look up the referenced property shape.

Use IRI identifiers for named resources and scoped blank-node identifiers for
anonymous shapes. `Term` also retains typed, language-tagged, directional
and triple terms. A term being representable does not establish that an execution
engine supports it in a specific SHACL position.

`new` creates an empty declaration with the documented defaults, and `with_*`
builders append or set individual fields. Checked types such as `LanguageTag`,
`CodeIdentifier`, `NodeExpression` and `NodeKindParameter` enforce their own
construction and decoding invariants.

## Choose the next guide

- [Shapes and constraints](shapes-and-constraints.md) describes paths, targets,
  condition references and type alternatives.
- [Values and identity](values-and-identity.md) explains the five caller-owned
  generic roles.
- [Serialization and integration](serialization-and-integration.md) describes
  identity preservation, decoding and the structural/engine boundary.
