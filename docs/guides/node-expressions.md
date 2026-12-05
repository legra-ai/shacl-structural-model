---
title: Node expressions
permalink: /node-expressions/
nav_order: 4
grapharch:
  subject: urn:shacl-structural-model:guide:node-expressions
---

# Node expressions

`NodeExpression<Value, Named>` is a checked expression tree, not an evaluator.
It retains typed operands, caller-owned constants and references, optional source
identity, and the function's declared output contract.

## Expression declarations

`NodeExpression` follows [SHACL 1.2 Node Expressions, Working Draft 16 November 2026](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/)
and the SPARQL-based forms of [SHACL 1.2 SPARQL Extensions, Working Draft 22 October 2026](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261022/).
`ExpressionForm` has one variant per node-expression function, and each
declaration cites its draft section:

| Function | Model | Draft section |
| --- | --- | --- |
| IRI, literal and triple-term constants | `ExpressionForm::Constant(Value)` | [3.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x3-1-constant-node-expressions) |
| `shnex:EmptyExpression` (`[]`) | `ExpressionForm::Empty` | [4.1.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#EmptyExpression) |
| `shnex:var` (`"focusNode"`) | `ExpressionForm::Var(VariableName)` | [4.1.2](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-1-2-var-expressions) |
| List expressions | `ExpressionForm::List(ConstantList)` | [4.1.3](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ListExpression) |
| `shnex:pathValues`, `shnex:focusNode` | `ExpressionForm::PathValues { path, path_node, focus_node }` | [4.1.4](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-1-4-path-values-expressions) |
| `shnex:exists` | `ExpressionForm::Exists` | [4.1.5](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ExistsExpression) |
| `shnex:if`, `shnex:then`, `shnex:else` | `ExpressionForm::If { condition, branches: IfBranches }` | [4.1.6](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#IfExpression) |
| `shnex:distinct` | `ExpressionForm::Distinct` | [4.2.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#DistinctExpression) |
| `shnex:intersection` | `ExpressionForm::Intersection` | [4.2.2](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#IntersectionExpression) |
| `shnex:concat` | `ExpressionForm::Concat` | [4.2.3](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ConcatExpression) |
| `shnex:remove`, `shnex:nodes` | `ExpressionForm::Remove { remove, nodes }` | [4.2.4](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-2-4-remove-expressions) |
| `shnex:filterShape` | `ExpressionForm::FilterShape { shape, nodes }` | [4.2.5](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#FilterShapeExpression) |
| `shnex:limit`, `shnex:offset` | `ExpressionForm::Limit`, `ExpressionForm::Offset` | [4.2.6](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#LimitExpression), [4.2.7](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-2-7-offset-expressions) |
| `shnex:orderBy`, `shnex:desc` | `ExpressionForm::OrderBy { order_by, nodes, descending }` | [4.2.8](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-2-8-orderby-expressions) |
| `shnex:flatMap`, `shnex:findFirst`, `shnex:matchAll` | `ExpressionForm::FlatMap`, `FindFirst`, `MatchAll` (optional `nodes`) | [4.3](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-3-advanced-sequence-operations) |
| `shnex:count`, `shnex:min`, `shnex:max`, `shnex:sum` | `ExpressionForm::Aggregate { aggregate: Aggregate, input }` | [4.4](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-4-aggregation-expressions) |
| `shnex:instancesOf`, `shnex:nodesMatching` | `ExpressionForm::InstancesOf`, `ExpressionForm::NodesMatching` | [4.5.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#InstancesOfExpression), [4.5.2](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x4-5-2-nodes-matching-expressions) |
| `shnex:conformsToShape` | `ExpressionForm::ConformsToShape { node, shape }` | [4.5.3](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ConformsToShapeExpression) |
| The 77 `sparql:<NAME>` functions | `ExpressionForm::Sparql { function: SparqlFunction, arguments }` | [5](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x5-sparql-functions) |
| `sh:select`, `sh:sparqlExpr`, `sh:prefixes` | `ExpressionForm::Select`, `ExpressionForm::SparqlExpr` (`SparqlExpressionText`) | SPARQL [6.1](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261022/#x6-1-select-expressions), [6.2](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261022/#x6-2-sparql-expr-expressions) |
| Custom named and list parameter expressions | `ExpressionForm::CustomNamed(Vec<NamedArgument>)`, `ExpressionForm::CustomList { function, arguments }` | [6.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x6-1-custom-named-parameter-functions), [6.2](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x6-2-custom-list-parameter-functions) |
| `shnex:arg` | `ExpressionForm::Arg(ArgumentKey)` | [6.3](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ArgExpression) |
| `sh:NamedParameterExpressionFunction`, `sh:ListParameterExpressionFunction`, `sh:bodyExpression`, `sh:keyParameter` | `ExpressionFunction { id, style: ParameterStyle, parameters, body }`, `Parameter::key_parameter` | [6](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x6-custom-node-expressions) |
| `sh:expression` | `Component::Expression(ExpressionConstraint)` | [7.1](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#ExpressionConstraintComponent) |
| `sh:nodeByExpression` | `Component::NodeByExpression(NodeExpression)` | [7.2](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/#x7-2-sh-nodebyexpression) |

Built-in named parameter functions keep their parameters as typed fields.
List parameter functions (`sparql:` functions, `shnex:conformsToShape`, custom
list functions) keep positional argument lists; custom named parameter
expressions keep keyed `NamedArgument`s. A single list argument written without
its list is the same call and is stored as a one-member list.
`output_contract()` returns the `OutputContract` each draft section defines:
exactly one or at most one node, an ordered sequence, a distinct sequence, a
set in implementation-dependent order, or the contract of the selected branch,
function body or argument expression. The drafts define no unordered
multiset. `function_name()` returns the draft's function IRI.

Nested expressions are checked when built: sequence and alternative paths have
at least two members, `shnex:var` names are non-empty, a custom named parameter
expression has an argument, and `If` cannot omit both branches. A tree is capped
at depth 64 and at 4096 expression, path and list-member nodes; each node's
footprint is computed once from its children's. Decoding uses an unchecked wire
tree under `DecodeLimits` (by default wire depth 128, 32768 deserializer calls
and 1 MiB of visited text) and then applies the same checks bottom-up.
`NodeExpression::deserialize_with_limits` accepts tighter caller budgets. Cap
source bytes too: a format decoder may allocate text before a visitor sees it.
Bounds apply per expression, not per dataset. Constants and shape references
are caller-owned terms: the consumer checks that a constant is not a blank
node, that integers are valid, and that function arities match SPARQL.
Evaluation, scope handling, failure propagation and shapes-graph resolution
remain consumer-owned.


## Build and inspect an expression

```rust
use iri_rfc3987::Iri;
use shacl_structural_model::{ExpressionForm, FunctionName, NodeExpression, ShaclPath, vocabulary};

type Expression<'a> = NodeExpression<&'a str, Iri<&'a str>>;

let path: Expression<'static> = NodeExpression::try_new(ExpressionForm::PathValues {
    path: ShaclPath::Predicate(Iri::parse("urn:name").unwrap()),
    path_node: Some("path-source"),
    focus_node: Some(Box::new(NodeExpression::focus_node())),
}).unwrap();
assert_eq!(path.function_name(), FunctionName::BuiltIn(vocabulary::PATH_VALUES_EXPRESSION));
let encoded = serde_json::to_vec(&path).unwrap();
assert_eq!(serde_json::from_slice::<Expression<'_>>(&encoded).unwrap(), path);
```

## Consumer responsibilities

`output_contract()` describes the declaration's sequence/set/cardinality
contract; it does not produce output nodes. The consumer supplies graph access,
variable and focus-node scope, shape lookup, custom function implementations,
SPARQL execution and failure propagation. It must check the meaning of opaque
constants and integer parameters before evaluating them.

Use the expression's structural budget and a separate source-byte limit together.
A Serde format reader may allocate text before invoking the model's visitor, so
an expression-tree budget does not by itself cap input buffering.
