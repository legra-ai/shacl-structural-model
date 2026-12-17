---
title: Specification coverage
permalink: /specification-coverage/
nav_order: 10
grapharch:
  subject: urn:shacl-structural-model:guide:specification-coverage
---
# Specification coverage

This report inventories the SHACL specifications that this crate follows and
states, feature by feature, whether the structural model represents it. It is
a breadth inventory of declarations, not source-code coverage, a validator
conformance score or a W3C certificate.

Baselines:

- [SHACL 1.0 Recommendation](https://www.w3.org/TR/shacl/), Part A (Core) and Part B (SHACL-SPARQL), 20 July 2017.
- [SHACL Advanced Features](https://www.w3.org/TR/shacl-af/), Working Group Note, 8 June 2017.
- [SHACL 1.2 Core](https://www.w3.org/TR/2026/WD-shacl12-core-20261116/), Working Draft, 16 November 2026.
- [SHACL 1.2 Node Expressions](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/), Working Draft, 16 November 2026.
- [SHACL 1.2 SPARQL Extensions](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261022/), Working Draft, 22 October 2026.
- [SHACL 1.2 Inference Rules](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261110/), Working Draft, 10 November 2026.

SHACL-JS is outside the model's scope (ADR 0001) and is not counted.

## Status values

| Status | Meaning |
| --- | --- |
| Represented | A typed declaration (type, variant or field) holds the feature, with constructor/Serde checks where the model owns them. |
| Boundary | The feature is evaluation semantics. The model retains the declarations it needs; the evaluator decides the outcome. |
| Not represented | No model type holds the feature. Each such row is a gap. |

Evidence names a Rust type, variant or field and, where one exists, the
integration test that exercises it. `scripts/test_specification_coverage.py`
recomputes the summary below from the tables, checks that every cited
identifier and test file exists in the repository, and fails on drift.

<!-- specification-coverage:start -->
## Summary

| Specification | Represented | Boundary | Not represented | Total | Represented share |
| --- | ---: | ---: | ---: | ---: | ---: |
| SHACL 1.0 Core | 51 | 6 | 2 | 59 | 86.4% |
| SHACL 1.0 SPARQL | 7 | 3 | 0 | 10 | 70.0% |
| SHACL-AF | 18 | 3 | 0 | 21 | 85.7% |
| SHACL 1.2 Core | 32 | 4 | 3 | 39 | 82.1% |
| SHACL 1.2 Node Expressions | 31 | 2 | 0 | 33 | 93.9% |
| SHACL 1.2 SPARQL Extensions | 7 | 2 | 2 | 11 | 63.6% |
| SHACL 1.2 Inference Rules | 20 | 1 | 0 | 21 | 95.2% |
| All specifications | 166 | 21 | 7 | 194 | 85.6% |
<!-- specification-coverage:end -->

Rows are unweighted: one constraint component and one whole report vocabulary
count the same. Boundary rows are not failures of this crate; they name work a
validator, query engine or rule engine must do.

## SHACL 1.2 gaps

SHACL 1.2 is always in scope. These 1.2 items are not represented today:

| Gap | Specification | Why it is open |
| --- | --- | --- |
| Validation report and result vocabulary, restated for 1.2 | SHACL 1.2 Core | Planned for a separate `shacl-report-model` crate (ADR 0001); results are produced by a run, not declared in a shapes graph. |
| `sh:detail`, `sh:ShaclActivity`, `sh:ShaclAgent`, `sh:usedDataGraph`, `sh:usedShapesGraph`, `sh:usedRulesGraph` | SHACL 1.2 Core | Same report crate. |
| `sh:conformsToShapesGraph`, `sh:shapesGraphWellFormed`, `sh:conformanceDisallows` | SHACL 1.2 Core | Same report crate. |
| `sh:update`, `sh:SPARQLUpdateExecutable` | SHACL 1.2 SPARQL Extensions | Declared by the vocabulary without semantics in any dated draft section. |
| `sh:describe`, `sh:SPARQLDescribeExecutable` | SHACL 1.2 SPARQL Extensions | Declared by the vocabulary without semantics in any dated draft section. |

The vocabulary census (`tests/vocabulary_census.rs`) keeps the same terms on
its `NOT_YET_MODELLED` list, so a newly vendored term cannot slip past this
report unclassified.

## SHACL 1.0 Core

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:NodeShape` | 2.1 | Represented | `NodeShape`, `tests/property_round_trip.rs` | |
| `sh:PropertyShape`, `sh:path` | 2.3 | Represented | `PropertyShape`, `tests/property_round_trip.rs` | |
| Predicate path | 2.3.1.1 | Represented | `ShaclPath::Predicate`, `tests/compiled_patterns.rs` | |
| Sequence path | 2.3.1.2 | Represented | `ShaclPath::Sequence` | Local arity checked. |
| `sh:alternativePath` | 2.3.1.3 | Represented | `ShaclPath::Alternative` | Local arity checked. |
| `sh:inversePath` | 2.3.1.4 | Represented | `ShaclPath::Inverse` | |
| `sh:zeroOrMorePath` | 2.3.1.5 | Represented | `ShaclPath::ZeroOrMore` | |
| `sh:oneOrMorePath` | 2.3.1.6 | Represented | `ShaclPath::OneOrMore` | |
| `sh:zeroOrOnePath` | 2.3.1.7 | Represented | `ShaclPath::ZeroOrOne` | |
| `sh:targetNode` | 2.1.3.1 | Represented | `Target::Node`, `tests/core12_targets_values.rs` | 1.2 widens the value to a node expression. |
| `sh:targetClass` | 2.1.3.2 | Represented | `Target::Class`, `tests/named_roles.rs` | |
| Implicit class targets | 2.1.3.3 | Represented | `Target::ImplicitClass`, `ClassDeclaration::RdfsClass`, `tests/target_identity.rs` | |
| `sh:targetSubjectsOf` | 2.1.3.4 | Represented | `Target::SubjectsOf`, `tests/named_roles.rs` | |
| `sh:targetObjectsOf` | 2.1.3.5 | Represented | `Target::ObjectsOf`, `tests/named_roles.rs` | |
| `sh:severity`, `sh:Violation`, `sh:Warning`, `sh:Info` | 2.1.4 | Represented | `Severity`, `tests/typed_values.rs` | |
| `sh:message` | 2.1.5 | Represented | `NodeShape::messages`, `PropertyShape::messages` | |
| `sh:deactivated` | 2.1.6 | Represented | `NodeShape::deactivated`, `tests/core12_annotations.rs` | Held as a 1.2 node expression. |
| `sh:name`, `sh:description` | 2.3.2 | Represented | `PropertyShape::names`, `PropertyShape::descriptions` | |
| `sh:order` | 2.3.2 | Represented | `PropertyShape::order` | Original numeric literal kept. |
| `sh:group`, `sh:PropertyGroup` | 2.3.2 | Represented | `PropertyShape::group`, `PropertyGroup`, `tests/core12_annotations.rs` | |
| `sh:defaultValue` | 2.3.2 | Represented | `PropertyShape::default_value`, `tests/core12_targets_values.rs` | |
| `sh:class` | 4.1.1 | Represented | `Component::Class`, `tests/core12_parameter_values.rs` | |
| `sh:datatype` | 4.1.2 | Represented | `Component::Datatype`, `tests/core12_parameter_values.rs` | |
| `sh:nodeKind` | 4.1.3 | Represented | `Component::NodeKind`, `NodeKind`, `tests/core12_parameter_values.rs` | |
| `sh:minCount` | 4.2.1 | Represented | `Component::MinCount`, `tests/count_parameters.rs` | |
| `sh:maxCount` | 4.2.2 | Represented | `Component::MaxCount`, `tests/count_parameters.rs` | |
| `sh:minExclusive` | 4.3.1 | Represented | `Component::MinExclusive`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:minInclusive` | 4.3.2 | Represented | `Component::MinInclusive`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:maxExclusive` | 4.3.3 | Represented | `Component::MaxExclusive`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:maxInclusive` | 4.3.4 | Represented | `Component::MaxInclusive`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:minLength` | 4.4.1 | Represented | `Component::MinLength`, `tests/count_parameters.rs` | |
| `sh:maxLength` | 4.4.2 | Represented | `Component::MaxLength`, `tests/count_parameters.rs` | |
| `sh:pattern`, `sh:flags` | 4.4.3 | Represented | `Component::Pattern`, `tests/pattern_parameters.rs` | Caller-owned compiled pattern type. |
| `sh:languageIn` | 4.4.4 | Represented | `Component::LanguageIn`, `LanguageTag`, `tests/language_ranges.rs` | BCP 47 tags checked. |
| `sh:uniqueLang` | 4.4.5 | Represented | `Component::UniqueLang`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:equals` | 4.5.1 | Represented | `Component::Equals`, `tests/core12_parameter_values.rs` | |
| `sh:disjoint` | 4.5.2 | Represented | `Component::Disjoint`, `tests/core12_parameter_values.rs` | |
| `sh:lessThan` | 4.5.3 | Represented | `Component::LessThan`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:lessThanOrEquals` | 4.5.4 | Represented | `Component::LessThanOrEquals`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:not` | 4.6.1 | Represented | `Component::Not`, `tests/rdf_identity.rs` | |
| `sh:and` | 4.6.2 | Represented | `Component::And`, `tests/rdf_identity.rs` | |
| `sh:or` | 4.6.3 | Represented | `Component::Or`, `tests/rdf_identity.rs` | |
| `sh:xone` | 4.6.4 | Represented | `Component::Xone`, `tests/rdf_identity.rs` | |
| `sh:node` | 4.7.1 | Represented | `Component::Node`, `tests/rdf_identity.rs` | |
| `sh:property` | 4.7.2 | Represented | `NodeShape::property_shapes`, `PropertyShape::property_shapes` | |
| `sh:qualifiedValueShape`, `sh:qualifiedMinCount`, `sh:qualifiedMaxCount`, `sh:qualifiedValueShapesDisjoint` | 4.7.3 | Represented | `Component::QualifiedValueShape`, `tests/rdf_identity.rs` | |
| `sh:closed`, `sh:ignoredProperties` | 4.8.1 | Represented | `Component::Closed`, `Closedness`, `tests/core12_components.rs` | |
| `sh:hasValue` | 4.8.2 | Represented | `Component::HasValue`, `tests/iri_capacity.rs` | |
| `sh:in` | 4.8.3 | Represented | `Component::In`, `tests/vocabulary_census/modelled.rs` | No dedicated round-trip test yet. |
| `sh:shapesGraph` | 3.1 | Represented | `GraphLink`, `GraphLinkKind::ShapesGraph`, `tests/graph_declarations.rs` | |
| `sh:entailment` | 3.3 | Represented | `EntailmentDeclaration`, `tests/graph_declarations.rs` | |
| Validation report: `sh:ValidationReport`, `sh:conforms`, `sh:result` | 3.6 | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | Planned `shacl-report-model` crate. |
| Validation result properties: `sh:focusNode`, `sh:resultPath`, `sh:value`, `sh:sourceShape`, `sh:sourceConstraintComponent`, `sh:sourceConstraint`, `sh:resultSeverity`, `sh:resultMessage`, `sh:detail` | 3.6.2 | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | Planned `shacl-report-model` crate. |
| Focus nodes, value nodes and conformance checking | 3.4, 4 | Boundary | `Component`, `Target` | Validators evaluate the retained declarations. |
| Shapes-graph well-formedness beyond local arity and tag checks | Appendix A | Boundary | `Component`, `ShaclPath` | Cross-triple syntax rules need the whole graph. |
| SHACL instance and subclass semantics | 1.5 | Boundary | `Component::Class`, `Target::Class` | `rdfs:subClassOf` traversal is a data-graph query. |
| Value-range comparisons and regular-expression matching | 4.3, 4.4.3 | Boundary | `Component::MinExclusive`, `Component::Pattern` | Datatype value spaces and regex engines are consumer-owned. |
| `owl:imports` closure of the shapes graph | 3.2 | Boundary | `GraphLink` | Loading and import resolution are I/O. |
| Failures and recursive shapes | 3.4.1, 3.4.2 | Boundary | `Component::Node` | Recursion handling is processor-defined. |

## SHACL 1.0 SPARQL

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:sparql`, `sh:SPARQLConstraint`, `sh:select` | 5.1 | Represented | `Component::Sparql`, `SparqlConstraint`, `tests/advanced_features.rs` | |
| `sh:message`, `sh:deactivated` on SPARQL constraints | 5.1 | Represented | `SparqlConstraint::messages`, `SparqlConstraint::deactivated` | |
| `sh:prefixes`, `sh:declare`, `sh:PrefixDeclaration`, `sh:prefix`, `sh:namespace` | 5.2.1 | Represented | `SparqlQuery::prefixes`, `PrefixDeclarations`, `PrefixDeclaration`, `tests/advanced_features.rs` | `owl:imports` of prefix resources retained. |
| `sh:ConstraintComponent`, `sh:parameter`, `sh:Parameter` | 6.1 | Represented | `CustomConstraintComponent`, `Parameter`, `tests/advanced_features.rs` | |
| `sh:optional` | 6.1 | Represented | `Parameter::optional` | |
| `sh:labelTemplate` | 6.1 | Represented | `CustomConstraintComponent::label_templates` | |
| `sh:validator`, `sh:nodeValidator`, `sh:propertyValidator`, `sh:SPARQLAskValidator`, `sh:SPARQLSelectValidator` | 6.2 | Represented | `SparqlValidator`, `SparqlSelectOrAsk`, `CustomConstraintComponent::node_validators` | |
| Pre-bound variables and `$PATH` substitution | 5.3, 6.3 | Boundary | `SparqlQuery` | Query text is kept unparsed. |
| SPARQL query parsing and execution | 5.3 | Boundary | `SparqlQuery` | Query engine owned by the consumer. |
| Validator selection and parameter-value cardinality | 6.2.3 | Boundary | `CustomConstraint`, `ParameterValues` | |

## SHACL-AF

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:SPARQLTarget`, `sh:target` | 5.1 | Represented | `Target::Sparql`, `SparqlTarget`, `tests/advanced_features.rs` | |
| `sh:SPARQLTargetType`, custom target instances | 5.2 | Represented | `SparqlTargetType`, `CustomTarget`, `tests/target_identity.rs` | |
| `sh:resultAnnotation`, `sh:annotationProperty`, `sh:annotationValue`, `sh:annotationVarName` | 4 | Represented | `ResultAnnotation`, `tests/advanced_features.rs` | |
| `sh:Function`, `sh:SPARQLFunction`, `sh:returnType` | 6 | Represented | `ShaclFunction`, `tests/advanced_features.rs` | |
| Focus node expression `sh:this` | 7.1 | Represented | `ExpressionForm::Var`, `VariableName` | Superseded; modelled by the 1.2 replacement. |
| Constant term expressions | 7.2 | Represented | `ExpressionForm::Constant` | |
| Function expressions | 7.3 | Represented | `ExpressionForm::CustomList` | Superseded; modelled by the 1.2 list parameter form. |
| Path expressions with `sh:nodes` | 7.4 | Represented | `ExpressionForm::PathValues` | Superseded; modelled by `shnex:pathValues`. |
| `sh:filterShape` | 7.5 | Represented | `ExpressionForm::FilterShape` | Superseded; modelled by `shnex:filterShape`. |
| `sh:intersection` | 7.6 | Represented | `ExpressionForm::Intersection` | Superseded; modelled by `shnex:intersection`. |
| `sh:union` | 7.7 | Represented | `ExpressionForm::Concat` | Superseded; modelled by `shnex:concat`. |
| `sh:minus` | 7.8 | Represented | `ExpressionForm::Remove` | Superseded; modelled by `shnex:remove`. |
| `sh:values` | 8.1 | Represented | `PropertyShape::values`, `tests/core12_targets_values.rs` | |
| `sh:ExpressionConstraintComponent`, `sh:expression` | 9 | Represented | `Component::Expression`, `ExpressionConstraint` | |
| `sh:rule`, `sh:Rule` | 10.1 | Represented | `ShaclRule`, `NodeShape::rules`, `tests/advanced_features.rs` | |
| `sh:condition` on rules | 10.2 | Represented | `ShaclRule::conditions` | |
| `sh:order` and `sh:deactivated` on rules | 10.3 | Represented | `ShaclRule::order`, `ShaclRule::deactivated` | |
| `sh:TripleRule`, `sh:subject`, `sh:predicate`, `sh:object` | 10.4 | Represented | `TripleRule`, `RuleKind::Triple`, `tests/advanced_features.rs` | |
| Node expression evaluation | 7 | Boundary | `NodeExpression` | |
| Rule execution order and iteration | 10.3 | Boundary | `ShaclRule` | |
| Function registration and invocation | 6 | Boundary | `ShaclFunction` | |

`sh:SPARQLRule` and `sh:construct` are counted once, in the 1.2 Inference
Rules table, where `RuleKind::Sparql` and `SparqlRuleDeclaration` model them.

## SHACL 1.2 Core

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:Debug`, `sh:Trace` and custom severities | 3.1.4 | Represented | `Severity::Debug`, `Severity::Trace`, `Severity::Custom` | |
| `sh:targetNode` node expressions | 3.1.3.1 | Represented | `Target::Node`, `tests/core12_targets_values.rs` | |
| `sh:ShapeClass` implicit class targets | 3.1.3.3 | Represented | `ClassDeclaration::ShapeClass`, `tests/core12_targets_values.rs` | |
| `sh:targetWhere` | 3.1.3.6 | Represented | `Target::Where`, `tests/core12_targets_values.rs` | |
| `sh:shape` explicit shape targets | 3.1.3.7 | Represented | `ExplicitShapeTarget`, `tests/core12_targets_values.rs` | Data-graph record. |
| `sh:deactivated` node expressions | 3.1.6 | Represented | `PropertyShape::deactivated`, `tests/core12_annotations.rs` | |
| `sh:deactivated` reifiers on constraint triples | 3.1.6 | Represented | `ConstraintDeactivation`, `tests/core12_annotations.rs` | |
| `sh:condition` shape conditions | 3.1.7 | Represented | `NodeShape::conditions`, `tests/core12_shape_conditions.rs` | |
| `sh:values`, `sh:defaultValue` node expressions | 5, 6.9.4.2 | Represented | `PropertyShape::values`, `PropertyShape::default_value`, `tests/core12_targets_values.rs` | |
| `sh:class` and `sh:datatype` list forms | 6.10.1.1, 6.10.1.2 | Represented | `NamedOrList`, `tests/core12_parameter_values.rs` | |
| `sh:TripleTerm` node kind | 6.10.1.3 | Represented | `NodeKind::TripleTerm`, `tests/core12_parameter_values.rs` | |
| `sh:singleLine` | 6.10.4.4 | Represented | `Component::SingleLine`, `tests/core12_single_line.rs` | At risk in the draft. |
| `sh:memberShape` | 6.10.5.1 | Represented | `Component::MemberShape`, `tests/core12_lists.rs` | |
| `sh:minListLength` | 6.10.5.2 | Represented | `Component::MinListLength`, `tests/core12_lists.rs` | |
| `sh:maxListLength` | 6.10.5.3 | Represented | `Component::MaxListLength`, `tests/core12_lists.rs` | |
| `sh:uniqueMembers` | 6.10.5.4 | Represented | `Component::UniqueMembers`, `tests/core12_lists.rs` | |
| `sh:subsetOf` | 6.10.6.3 | Represented | `Component::SubsetOf`, `tests/core12_components.rs` | |
| `sh:someValue` | 6.10.8.3 | Represented | `Component::SomeValue`, `tests/core12_components.rs` | |
| `sh:reifierShape`, `sh:reificationRequired` | 6.10.8.5 | Represented | `Component::ReifierShape`, `tests/core12_components.rs` | Absent flag distinct from `false`. |
| `sh:closed sh:ByTypes` | 6.10.9.1 | Represented | `Closedness::ByTypes`, `tests/core12_components.rs` | |
| `sh:rootClass` | 6.10.9.4 | Represented | `Component::RootClass`, `tests/core12_components.rs` | |
| `sh:uniqueValuesFor` | 6.10.9.5 | Represented | `Component::UniqueValuesFor`, `tests/core12_components.rs` | |
| `sh:intent`, `sh:formalized` | 6.11.2 | Represented | `ShapeAnnotations::intents`, `Intent`, `tests/core12_annotations.rs` | |
| `sh:agentInstruction` | 6.11.3 | Represented | `ShapeAnnotations::agent_instructions`, `tests/core12_annotations.rs` | |
| `sh:codeIdentifier` | 6.11.4 | Represented | `CodeIdentifier`, `tests/core12_annotations.rs` | |
| `sh:codeType` | 6.11.5 | Represented | `ShapeAnnotations::code_type` | |
| `sh:unit` | 6.11.6 | Represented | `ShapeAnnotations::units` | |
| `sh:group`, `sh:PropertyGroup` with `sh:order` | 6.11.8 | Represented | `PropertyGroup`, `tests/core12_annotations.rs` | |
| `sh:Graph`, `sh:DataGraph`, `sh:ShapesGraph` | 6.1, 6.2 | Represented | `GraphTypeDeclaration`, `GraphRole`, `tests/graph_declarations.rs` | |
| `sh:shapesGraph`, `sh:dataGraph`, `sh:suggestedShapesGraph` | 6.5, 6.6 | Represented | `GraphLink`, `GraphLinkKind::SuggestedShapesGraph`, `tests/graph_declarations.rs` | |
| `sh:entailment` | 1.4 | Represented | `EntailmentDeclaration`, `Entailment`, `tests/graph_declarations.rs` | |
| `sh:incomplete`, `sh:incompleteURIStart` | 6.9.3.1 | Represented | `IncompleteNode`, `IncompleteUriStart`, `tests/graph_declarations.rs` | Data-graph records. |
| Validation report and result vocabulary, restated for 1.2 | 6.12 | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | **1.2 gap.** Planned `shacl-report-model` crate. |
| `sh:detail`, `sh:ShaclActivity`, `sh:ShaclAgent`, `sh:usedDataGraph`, `sh:usedShapesGraph`, `sh:usedRulesGraph` | 6.12 | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | **1.2 gap.** Report provenance. |
| `sh:conformsToShapesGraph`, `sh:shapesGraphWellFormed`, `sh:conformanceDisallows` | 6.12 | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | **1.2 gap.** Report conformance claims. |
| SHACL list well-formedness for list components | 6.10.5 | Boundary | `Component::MemberShape` | Needs the data graph. |
| `sh:ByTypes` closure computation | 6.10.9.1 | Boundary | `Closedness::ByTypes` | Needs types and applicable shapes. |
| Incomplete-data semantics | 6.9.3 | Boundary | `IncompleteNode` | |
| Validation semantics for 1.2 components | 6.10 | Boundary | `Component` | |

## SHACL 1.2 Node Expressions

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| IRI, literal and triple-term constants | 3.1 | Represented | `ExpressionForm::Constant`, `tests/node_expressions.rs` | Blank nodes are never constants. |
| `shnex:EmptyExpression` | 4.1.1 | Represented | `ExpressionForm::Empty` | |
| `shnex:var` | 4.1.2 | Represented | `ExpressionForm::Var`, `VariableName` | |
| List expressions | 4.1.3 | Represented | `ExpressionForm::List`, `ConstantList` | |
| `shnex:pathValues`, `shnex:focusNode` | 4.1.4 | Represented | `ExpressionForm::PathValues` | |
| `shnex:exists` | 4.1.5 | Represented | `ExpressionForm::Exists` | |
| `shnex:if`, `shnex:then`, `shnex:else` | 4.1.6 | Represented | `ExpressionForm::If`, `IfBranches` | |
| `shnex:distinct` | 4.2.1 | Represented | `ExpressionForm::Distinct` | |
| `shnex:intersection` | 4.2.2 | Represented | `ExpressionForm::Intersection` | |
| `shnex:concat` | 4.2.3 | Represented | `ExpressionForm::Concat` | |
| `shnex:remove`, `shnex:nodes` | 4.2.4 | Represented | `ExpressionForm::Remove` | |
| `shnex:filterShape` | 4.2.5 | Represented | `ExpressionForm::FilterShape` | |
| `shnex:limit` | 4.2.6 | Represented | `ExpressionForm::Limit` | |
| `shnex:offset` | 4.2.7 | Represented | `ExpressionForm::Offset` | |
| `shnex:orderBy`, `shnex:desc` | 4.2.8 | Represented | `ExpressionForm::OrderBy` | |
| `shnex:flatMap` | 4.3.1 | Represented | `ExpressionForm::FlatMap` | |
| `shnex:findFirst` | 4.3.2 | Represented | `ExpressionForm::FindFirst` | |
| `shnex:matchAll` | 4.3.3 | Represented | `ExpressionForm::MatchAll` | |
| `shnex:count` | 4.4 | Represented | `Aggregate::Count`, `tests/core12_targets_values.rs` | |
| `shnex:min` | 4.4 | Represented | `Aggregate::Min` | |
| `shnex:max` | 4.4 | Represented | `Aggregate::Max` | |
| `shnex:sum` | 4.4 | Represented | `Aggregate::Sum` | |
| `shnex:instancesOf` | 4.5.1 | Represented | `ExpressionForm::InstancesOf` | |
| `shnex:nodesMatching` | 4.5.2 | Represented | `ExpressionForm::NodesMatching` | |
| `shnex:conformsToShape` | 4.5.3 | Represented | `ExpressionForm::ConformsToShape` | |
| The 77 `sparql:` function expressions | 5 | Represented | `ExpressionForm::Sparql`, `SparqlFunction`, `tests/node_expressions.rs` | |
| Custom named parameter expressions | 6.1 | Represented | `ExpressionForm::CustomNamed`, `NamedArgument` | |
| Custom list parameter expressions | 6.2 | Represented | `ExpressionForm::CustomList` | |
| `shnex:arg` | 6.3 | Represented | `ExpressionForm::Arg`, `ArgumentKey` | |
| `sh:NamedParameterExpressionFunction`, `sh:ListParameterExpressionFunction`, `sh:bodyExpression`, `sh:keyParameter` | 6 | Represented | `ExpressionFunction`, `ParameterStyle`, `Parameter::key_parameter`, `tests/core12_targets_values.rs` | |
| `sh:nodeByExpression` | 7.2 | Represented | `Component::NodeByExpression`, `tests/core12_targets_values.rs` |  |
| Expression evaluation and output-node sequences | 2 | Boundary | `NodeExpression` | |
| SPARQL function evaluation | 5 | Boundary | `SparqlFunction` | |

`sh:expression` (7.1) is counted once, in the SHACL-AF table, where it first
appeared.

## SHACL 1.2 SPARQL Extensions

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| SPARQL-based constraints | 3 | Represented | `SparqlConstraint`, `tests/advanced_features.rs` | |
| `sh:deactivated` node expressions on SPARQL constraints | 3.2 | Represented | `SparqlConstraint::deactivated`, `tests/core12_annotations.rs` | |
| SPARQL-based constraint components and validators | 4 | Represented | `CustomConstraintComponent`, `SparqlValidator` | |
| SPARQL-based targets and target types | 5 | Represented | `SparqlTarget`, `SparqlTargetType` | |
| `sh:select` node expressions | 6.1 | Represented | `ExpressionForm::Select`, `SparqlExpressionText` | |
| `sh:sparqlExpr` node expressions | 6.2 | Represented | `ExpressionForm::SparqlExpr`, `SparqlExpressionText` | |
| SPARQL functions | 8 | Represented | `ShaclFunction` | |
| `sh:update`, `sh:SPARQLUpdateExecutable` | Vocabulary only | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | **1.2 gap.** No dated draft section defines semantics. |
| `sh:describe`, `sh:SPARQLDescribeExecutable` | Vocabulary only | Not represented | `NOT_YET_MODELLED` in `tests/vocabulary_census/not_yet_modelled.rs` | **1.2 gap.** No dated draft section defines semantics. |
| Pre-binding and query execution | 3.3 | Boundary | `SparqlQuery` | |
| SELECT/SPARQL expression evaluation | 6 | Boundary | `SparqlExpressionText` | |

## SHACL 1.2 Inference Rules

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| Rule types, `sh:SPARQLRule`, `sh:TripleRule`, other rule-type IRIs | 3.1 | Represented | `RuleType`, `RuleTyping`, `tests/inference_rules12.rs` | |
| `sh:rule` shape and global rules | 3.2 | Represented | `ShapeRuleLink`, `tests/inference_declarations.rs` | |
| `sh:condition` | 3.3 | Represented | `RuleMetadata::conditions`, `tests/inference_rules12.rs` | |
| `sh:deactivated` | 3.4 | Represented | `RuleMetadata::deactivated` | Absence distinct from `false`. |
| `sh:layer` | 3.5 | Represented | `RuleSchedule::layer`, `RuleNumber` | |
| `sh:order` | 3.6 | Represented | `RuleSchedule::order`, `RuleNumber` | Exact numeric comparison. |
| `sh:runOnce` | 3.7 | Represented | `RuleSchedule::run_once` | |
| `sh:expectedPredicate` | 3.8 | Represented | `RuleMetadata::expected_predicates` | |
| `sh:RuleSet` | 4 | Represented | `RuleSet`, `tests/inference_declarations.rs` | |
| `sh:hasRule` | 4 | Represented | `RuleSetMembership` | |
| `sh:includesRuleSet` | 4 | Represented | `RuleSetInclusion` | |
| `sh:RulesGraph` | 5 | Represented | `GraphRole::RulesGraph`, `tests/graph_declarations.rs` | |
| `sh:RulesEntailment` | 6.1 | Represented | `Entailment::Rules` | |
| Entailment using rule sets | 6.2 | Represented | `Entailment::Regime` | |
| `sh:tempTriple` | 7 | Represented | `InferredTripleReifier`, `InferenceAnnotation::TempTriple` | |
| `sh:sourceRule` | 9 | Represented | `InferenceAnnotation::SourceRule`, `tests/inference_rules12.rs` | |
| `sh:ruleProcessor` | 10 | Represented | `RuleProcessor`, `tests/inference_rules12.rs` | |
| SPARQL rules, `sh:construct`, `sh:prefixes` | 11.1 | Represented | `SparqlRuleDeclaration`, `ConstructQuery`, `RuleKind::Sparql` | |
| Triple rules, `sh:subject`, `sh:predicate`, `sh:object` | 11.2 | Represented | `TripleRuleDeclaration`, `RuleExpression`, `tests/inference_expressions.rs` | |
| `sh:SPARQLRuleTemplate` and template instances | 12 | Represented | `SparqlRuleTemplate`, `TemplateRuleDeclaration`, `tests/inference_rules12.rs` | |
| General execution: layers, iteration to fixpoint, temporary-triple removal, failure limits | 8 | Boundary | `RuleSchedule` | Rule engines own execution. |
