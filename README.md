# shacl-structural-model

[![crates.io](https://img.shields.io/crates/v/shacl-structural-model.svg)](https://crates.io/crates/shacl-structural-model)
[![Documentation](https://docs.rs/shacl-structural-model/badge.svg)](https://docs.rs/shacl-structural-model)
[![CI](https://github.com/legra-ai/shacl-structural-model/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/shacl-structural-model/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/shacl-structural-model.svg)](https://github.com/legra-ai/shacl-structural-model#license)

Typed SHACL declarations for Rust applications.

The crate represents node and property shapes, constraints, paths, targets,
annotations, SPARQL/AF declarations, SHACL 1.2 node expressions and inference-rule
records. Its generic roles let parsers, editors, serializers and execution
adapters retain their own RDF terms and compiled parameter representations.

It owns no RDF parser, graph store, validator, query engine or reasoner. Support
for a declaration is a structural capability, not a certificate that a consumer
executes it or implements a complete SHACL standard.

## Start with a declaration

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::Term;
use shacl_structural_model::{Component, NodeKind, NodeShape};

type Value = Term<&'static str>;
type Shape = NodeShape<Value, Value, Value, Value, Iri<&'static str>>;

let shape = Shape::new(Term::iri(Iri::parse("urn:shape").unwrap()))
    .with_component(Component::NodeKind(NodeKind::Iri.into()));
assert_eq!(shape.components[0].kind_name(), "nodeKind");
```

## Guides

- [Getting started](https://legra-ai.github.io/shacl-structural-model/getting-started/)
- [Shapes and constraints](https://legra-ai.github.io/shacl-structural-model/shapes-and-constraints/)
- [Values and identity](https://legra-ai.github.io/shacl-structural-model/values-and-identity/)
- [Node expressions](https://legra-ai.github.io/shacl-structural-model/node-expressions/)
- [SPARQL and Advanced Features](https://legra-ai.github.io/shacl-structural-model/sparql-and-af/)
- [Inference rule declarations](https://legra-ai.github.io/shacl-structural-model/inference-rules/)
- [Annotations and graphs](https://legra-ai.github.io/shacl-structural-model/annotations-and-graphs/)
- [Serialization and integration](https://legra-ai.github.io/shacl-structural-model/serialization-and-integration/)
- [Development and verification](https://legra-ai.github.io/shacl-structural-model/development/)
- [Specification coverage](https://legra-ai.github.io/shacl-structural-model/specification-coverage/)


The guides describe the current implementation and name the dated W3C drafts
followed by individual declarations. The baseline is the
[SHACL Recommendation](https://www.w3.org/TR/shacl/), with selected
[SHACL Advanced Features](https://www.w3.org/TR/shacl-af/) and SHACL 1.2 Core,
Node Expressions, SPARQL Extensions and Inference Rules declarations. SHACL-JS
is outside the model's scope. See the
[Rust API reference](https://docs.rs/shacl-structural-model/latest/shacl_structural_model/)
for type and method details.

## License

Licensed under Apache License, Version 2.0 or the MIT License, at your option.
