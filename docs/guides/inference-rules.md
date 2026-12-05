---
title: Inference rule declarations
permalink: /inference-rules/
nav_order: 6
grapharch:
  subject: urn:shacl-structural-model:guide:inference-rules
---

# Inference rule declarations

Use the `inference` module to retain a SHACL 1.2 inference programme without
collecting or executing its graph. Its records cover rule identity, metadata,
expressions, rule-set membership, templates, processors and inferred-triple
annotations.

## Rule and metadata records

The `inference` module describes the
[10 November 2026 Inference Rules draft](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/).
Its triple rules hold the full SHACL 1.2 node expressions above. It is
distinct from the AF declarations below. It does not execute rules or certify
inference-engine support.

| Declaration | Model | Draft section |
| --- | --- | --- |
| Rule types, `sh:SPARQLRule`, `sh:TripleRule` | `RuleType`, `RuleTyping { rule, rule_type }` | [3.1](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#rule-types) |
| `sh:rule` | `ShapeRuleLink` | [3.2](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#global-rules) |
| `sh:condition`, `sh:deactivated` | `RuleMetadata::conditions`, `RuleMetadata::deactivated` (`Option<bool>`) | [3.3](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#condition), [3.4](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#deactivated-rules) |
| `sh:layer`, `sh:order`, `sh:runOnce` | `RuleSchedule`, `RuleNumber` | [3.5](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#rule-layers), [3.6](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#rule-order), [3.7](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#run-once) |
| `sh:expectedPredicate` | `RuleMetadata::expected_predicates` | [3.8](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#expectedPredicate) |
| `sh:RuleSet`, `sh:hasRule`, `sh:includesRuleSet` | `RuleSet`, `RuleSetMembership`, `RuleSetInclusion` | [4](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#ruleSet) |
| `sh:RulesGraph` | `graph::GraphRole::RulesGraph` | [5](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#rules-graph) |
| `sh:RulesEntailment`, rule-set entailment | `graph::Entailment::Rules`, `graph::Entailment::Regime` | [6.1](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#RulesEntailment), [6.2](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#RuleSetEntailment) |
| `sh:tempTriple` | `InferredTripleReifier` with `InferenceAnnotation::TempTriple` | [7](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#tempTriple) |
| `sh:sourceRule` | `InferredTripleReifier` with `InferenceAnnotation::SourceRule` | [9](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#sourceRule) |
| `sh:ruleProcessor` | `RuleProcessor` on `RuleMetadata` and `RuleSet` | [10](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#ruleProcessor) |
| SPARQL rules: `sh:construct`, `sh:prefixes` | `SparqlRuleDeclaration`, `ConstructQuery` | [11.1](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#SPARQLRule) |
| Triple rules: `sh:subject`, `sh:predicate`, `sh:object` | `TripleRuleDeclaration`, `RuleExpression` | [11.2](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#TripleRule) |
| `sh:SPARQLRuleTemplate` and its instances | `SparqlRuleTemplate`, `TemplateParameter`, `TemplateRuleDeclaration` | [12](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/#SPARQLRuleTemplate) |

Every rule declaration carries a `RuleMetadata` that retains absence: an
absent `sh:deactivated` or `sh:runOnce` is `None`, distinct from explicit
`false`. `ResourceRef` (`Subject<Text>`) identities include scoped blank nodes.
The declarations accept shared RDF owned or borrowed text. Numeric `Eq`/hash retain
literal identity; `cmp_value` compares arbitrary-width exact values without
floating-point conversion, digit-buffer allocation or a general datatype engine.
`ConstructQuery` requires an `xsd:string` literal and does not parse it.
Constructors and nested JSON/Postcard decoding apply the same checks.

Rule-set includes, rule typings and reifier annotations remain individual
records; the consumer resolves references, cycles, membership, template
parameters and processor support without hydrating the relation. A rule's
global status requires the relevant shapes graph's associations, not merely
the selected rule set. Default application, scheduling, condition validation,
derived-triple computation, graph traversal, SPARQL execution and inference
remain consumer-owned. Existing AF declarations retain their own contract.


## Absence and exact numbers

Absence records what the source actually declares. It is separate from an
execution default: an omitted `run_once` is not an explicit `false`, and a missing
layer/order does not manufacture a numeric literal. The consuming scheduler
chooses how omitted fields affect its supported execution contract.

`RuleNumber` checks integer/decimal literals while retaining their lexical RDF
identity. Two lexical spellings with the same numeric value can therefore have
distinct `Eq`/hash identities. Use `cmp_value` for numeric ordering. This avoids
floating-point rounding and does not turn the model into a general datatype
reasoner.

Resolve rule-set inclusion and cycles in the consumer. Retain the individual
membership and annotation records while streaming; constructing a rule object
must not require materializing every rule or every derived triple.
