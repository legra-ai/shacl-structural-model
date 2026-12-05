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
use rdf_structural_model::{BlankNodeId, Literal};
use shacl_structural_model::{Component, DefaultTerm, NodeShape, PropertyShape, ShaclPath, Target};

let person: Iri<String> = "https://example.org/Person".parse().expect("valid IRI");
let name: Iri<String> = "https://example.org/name".parse().expect("valid IRI");

let name_shape = PropertyShape::<DefaultTerm>::new(
    DefaultTerm::BlankNode(BlankNodeId::try_new("urn:shapes:source".parse().unwrap(), "nameShape".to_owned()).unwrap()),
    ShaclPath::Predicate(name),
)
.with_component(Component::MinCount(DefaultTerm::literal(
    Literal::typed("1", "http://www.w3.org/2001/XMLSchema#integer".parse().unwrap()).unwrap(),
)));

let person_shape = NodeShape::<DefaultTerm>::new(
    DefaultTerm::iri("https://example.org/PersonShape".parse().expect("valid IRI")),
)
.with_target(Target::Class(person))
.with_property_shape(name_shape.id.clone());

assert_eq!(person_shape.property_count(), 1);
assert_eq!(name_shape.components[0].kind_name(), "minCount");
```


## Read the declaration

`NodeShape` identifies the shape and carries its targets, constraints, property
references, conditions, annotations and rules. `PropertyShape` adds a required
path. The example links the two shapes by identity; the model does not put them
in a global schema or look up the referenced property shape.

Use IRI identifiers for named resources and scoped blank-node identifiers for
anonymous shapes. `DefaultTerm` also retains typed, language-tagged, directional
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
