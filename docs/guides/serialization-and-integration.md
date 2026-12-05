---
title: Serialization and integration
permalink: /serialization-and-integration/
nav_order: 8
grapharch:
  subject: urn:shacl-structural-model:guide:serialization-and-integration
---

# Serialization and integration

The structural model is the boundary between a source reader and a consumer's
execution/storage design. Serialize the portable declarations; keep live graphs,
compiled queries, storage handles and validation resources in the consumer.

## Serialized values

The default terms use the shared `rdf-structural-model` foundation. Their
serialization supports JSON and non-self-describing binary formats such as
Postcard, including nested shapes, numeric lexical forms and directional
language messages. Blank nodes carry an explicit caller-assigned scope IRI;
use the same scope for intentionally shared identities and distinct scopes for
independent imports.

Applications still supply their own `Value`, `Count` and `Flags` without a
conversion layer. Their Serde support is conditional on those types. Model
support for RDF 1.2 triple terms and typed extensions does not establish SHACL
validator execution support for those features.


## JSON and binary formats

```rust
use shacl_structural_model::{Component, NodeKind, NodeShape};

let shape = NodeShape::<String>::new("shape-id".to_owned())
    .with_component(Component::NodeKind(NodeKind::Iri.into()));
let json = serde_json::to_vec(&shape).unwrap();
let binary = postcard::to_allocvec(&shape).unwrap();
assert_eq!(serde_json::from_slice::<NodeShape<String>>(&json).unwrap(), shape);
assert_eq!(postcard::from_bytes::<NodeShape<String>>(&binary).unwrap(), shape);
```

Checked deserialization applies the same invariants as checked constructors,
including nested expressions, node-kind list members and identifier values.
Malformed data fails rather than being repaired or silently discarded. The
selected caller types determine whether their own RDF values and named roles
can be serialized and checked on loading.

## Scope and memory

The crate exposes individual shapes and nested structural values. It does not
provide a document-sized `Schema` collection, so a parser can emit shapes one
at a time and let the caller decide whether to validate, serialize, persist,
or retain them. Collections inside a single shape represent that shape's
direct structural values; they are not a replacement for streaming an entire
input document.

This is a parsed structural model, not an RDF graph archive. Paths retain
their structure but not all RDF-list cell identities. Boolean parameters are checked,
and `sh:languageIn` members are checked basic language ranges. Regex patterns and flags retain
their RDF values or caller-defined compiled representations. Callers that need
exact source triples or graph context must retain those separately. `path_node`
can retain a path's source root for result reporting. Display helpers are
human-readable labels, not RDF or SPARQL serialization.

The parser/consumer checks RDF node kinds, cardinality, query syntax, shape
references and expression cycles. This crate does not inspect opaque `Value`
payloads or certify a declaration as well-formed. Serde rejects unrecognized
fields on shapes and declarations, rather than discarding them.


## An adapter's work

1. Read the source incrementally and check source-level RDF roles/cardinalities.
2. Build structural declarations with the caller's term and parameter types.
3. Retain source triples or identities separately where exact source reporting
   requires more than the structural model keeps.
4. Resolve shape references, graph associations and supported capabilities.
5. Compile or evaluate through the consumer's graph, query and resource APIs.

Representability, well-formed source syntax and executable support are separate
claims. An adapter should fail explicitly for constructs outside its selected
execution profile. It should not infer support merely from a matching Rust type.
