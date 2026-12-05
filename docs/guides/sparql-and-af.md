---
title: SPARQL and Advanced Features
permalink: /sparql-and-af/
nav_order: 5
grapharch:
  subject: urn:shacl-structural-model:guide:sparql-and-af
---

# SPARQL and Advanced Features

SPARQL and Advanced Features declarations retain the RDF values needed by a
consumer to prepare queries, bind parameters and report results. The crate
executes neither SPARQL nor SHACL-AF.

## Declaration families

| Declaration | Structural types |
| --- | --- |
| SELECT constraints, ASK/SELECT validators, result annotations | `SparqlConstraint`, `SparqlValidator`, `ResultAnnotation` |
| Query literals, prefix resources and imports | `SparqlQuery`, `PrefixDeclaration`, `PrefixDeclarations` |
| Custom components and parameter values | `CustomConstraintComponent`, `CustomConstraint`, `Parameter`, `ParameterValues` |
| Direct SPARQL targets and reusable target types | `SparqlTarget`, `SparqlTargetType`, `CustomTarget` |
| ASK/SELECT functions | `ShaclFunction`, `SparqlSelectOrAsk` |
| Triple and SPARQL rules, conditions, order and deactivation | `ShaclRule`, `RuleKind`, `TripleRule` |

Declarations retain source nodes and RDF-valued messages. Parameter values
are kept in full before an engine constructs query bindings. Prefix resources
and imports are references, so shared declarations need not be copied into
every query. Property shapes support targets as well as node shapes.
Implicit class targets and custom target-type identifiers use the caller's
RDF value type, preserving blank-node identity as well as named resources.

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, Literal, LiteralFacets, LiteralMetadata, Term};
use shacl_structural_model::{Component, NodeShape, SparqlConstraint, SparqlQuery};

type Value = Term<&'static str>;
type Shape = NodeShape<Value, Value, Value, Value, Iri<&'static str>>;

let blank = |label: &'static str| Term::BlankNode(
    BlankNodeId::try_new(Iri::parse("urn:shapes:source").unwrap(), label).unwrap()
);
let query_text = Literal::try_new(
    "SELECT $this WHERE { $this ex:status ex:Invalid }",
    LiteralMetadata::new(
        Iri::parse("http://www.w3.org/2001/XMLSchema#string").unwrap(),
        LiteralFacets::None,
    ),
).unwrap();
let query = SparqlQuery::new(Term::literal(query_text)).with_prefixes(blank("prefixes"));
let shape = Shape::new(blank("shape"))
    .with_component(Component::Sparql(Box::new(
        SparqlConstraint::new(blank("constraint"), query),
    )));
assert_eq!(shape.components[0].kind_name(), "sparql");
```


## Retain values before binding

A parameter declaration describes its named predicate and constraints; a
`ParameterValues` record keeps all supplied RDF values. Store those values before
choosing a query-binding or validation strategy. A custom component declaration
and a use of that component are distinct records.

Query text remains an RDF literal. Prefix declarations retain their resource
identity and import references, allowing several queries to refer to the same
prefix resource without copying its declarations. The consumer checks query
language, cardinality, syntax, imports and supported validators.

## Keep AF rules and 1.2 inference declarations distinct

`ShaclRule` and `RuleKind` describe AF rule declarations attached to a shape.
The [inference module](inference-rules.md) has separate types for SHACL 1.2 rule
scheduling, rule sets, templates and inferred-triple annotations. An execution
engine must explicitly select the contract it supports; similar property names
do not make the two rule models interchangeable.
