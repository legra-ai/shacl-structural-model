---
title: Annotations and graphs
permalink: /annotations-and-graphs/
nav_order: 7
grapharch:
  subject: urn:shacl-structural-model:guide:annotations-and-graphs
---

# Annotations and graphs

`ShapeAnnotations` is shared by node and property shapes. Its RDF-valued
fields preserve the caller's literal metadata and resource identity. Graph-level
associations, property-group ordering and reifier metadata remain individual
records, which a consumer can stream beside shapes.

## Annotation and graph records

The records below cite the Core draft followed by their declarations. Graph
roles and entailment values also connect to the inference-rules module; they do
not themselves resolve imports or select a reasoner.

| Declaration | Model | Draft section |
| --- | --- | --- |
| `sh:intent`, `sh:formalized` | `ShapeAnnotations::intents` (`Intent { statement, formalized }`) | [6.11.2](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#intent) |
| `sh:agentInstruction` | `ShapeAnnotations::agent_instructions` | [6.11.3](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#agentInstruction) |
| `sh:codeIdentifier` | `ShapeAnnotations::code_identifier` (`CodeIdentifier`) | [6.11.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#codeIdentifier) |
| `sh:codeType` | `ShapeAnnotations::code_type` | [6.11.5](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#codeType) |
| `sh:unit` | `ShapeAnnotations::units` | [6.11.6](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#unit) |
| `sh:group`, `sh:PropertyGroup` | `PropertyShape::group`, `PropertyGroup { id, order }` | [6.11.8](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#group) |
| `sh:Graph`, `sh:DataGraph`, `sh:ShapesGraph` | `graph::GraphTypeDeclaration { graph, role: GraphRole }` | [6.1](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#shapes-graph), [6.2](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#data-graph) |
| `sh:shapesGraph`, `sh:dataGraph`, `sh:suggestedShapesGraph` | `graph::GraphLink { from, kind: GraphLinkKind, to }` | [6.5](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#sh-shapes-graph), [6.6](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#sh-data-graph) |
| `sh:entailment` | `graph::EntailmentDeclaration { shapes_graph, entailment: Entailment }` | [1.4](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#shacl-rdfs) |
| `sh:incomplete`, `sh:incompleteURIStart` | `graph::IncompleteNode`, `graph::IncompleteUriStart` (data-graph records) | [6.9.3.1](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/#incomplete-data) |

## Shape characteristics

`Intent` retains an `sh:intent` statement and its optional `formalized` flag.
`CodeIdentifier` checks the documented ASCII identifier syntax on construction
and decoding. Units may be literals or IRIs; agent instructions retain language
and direction metadata. A `PropertyShape::group` reference points to a separate
`PropertyGroup` record, whose order remains the original RDF value.

`NodeShape::deactivated`, `PropertyShape::deactivated` and
`SparqlConstraint::deactivated` are optional node expressions. A Core boolean is
a constant expression; the consumer evaluates it and checks that its only output
node is `true` or `false`. `ConstraintDeactivation` retains a reifier on an
individual constraint triple.

## Severity and reports

Custom severity IRIs use checked owned `Iri<String>` independently of the
shape's generic `Named` role. Borrowing named paths and classes does not make
custom severity text borrowed.


`Severity` represents Violation, Warning, Info, Debug, Trace and a checked custom
IRI. Standard severities sort from most to least severe. The model classifies
Debug and Trace as non-violation messages and does not assign a standard policy
to custom severities. A validator chooses and records its conformance policy.

Validation reports and results are values produced by a validator. They belong
to the separate [`shacl-report-model`](https://legra-ai.github.io/shacl-report-model/)
crate rather than this shape-declaration crate; it reuses `Severity` and
`ShaclPath` from here.

## Graph associations and incomplete data

`GraphTypeDeclaration` describes a graph's role. `GraphLink` retains links among
data and shapes graphs. `EntailmentDeclaration` records a requested regime;
`IncompleteNode` and `IncompleteUriStart` retain data-graph incompleteness
metadata. These records retain references, not graph contents. The consumer
resolves links, imports, entailment support and incompleteness semantics.

### Inference graph vocabulary role

`GraphRole::InferenceGraph` retains the `sh:InferenceGraph` class declared by
the [W3C working-group vocabulary, revision `eca5c924` of 3 December 2026](https://github.com/w3c/data-shapes/blob/eca5c9245f9c51d907d8bc2c08a7df4fd9dd149c/shacl12-vocabularies/shacl.ttl#L52-L58).
It is a graph role, distinct from `RulesGraph`; `is_shapes_graph()` is false.
`GraphTypeDeclaration` can carry it with a caller-owned graph identifier and
round-trip it through JSON and Postcard. This is vocabulary-level representation;
the December 4 Inference Rules draft does not explicitly name this class, and
this model does not create, populate or execute an inference graph.
