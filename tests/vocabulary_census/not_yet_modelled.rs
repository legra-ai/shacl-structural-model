//! `sh:` terms that the model does not represent yet.
//!
//! SHACL 1.2 is the target specification, so every entry here is a gap to
//! close, not an exclusion: a term no SHACL 1.2 draft section defines yet.
//! Report terms are represented by the separate `shacl-report-model` crate
//! (see `report_model.rs`). Only SHACL-JS is outside the scope (ADR 0001).

const UPDATE: &str = "declared by the vocabularies without semantics in any SHACL 1.2 draft \
                      (Core, Node Expressions, SPARQL-Related Features, Inference Rules), so \
                      there is no dated section to model it from yet";

/// Each unmodelled term with the reason it is still missing.
pub(super) const NOT_YET_MODELLED: &[(&str, &str)] = &[
    ("update", UPDATE),
    ("SPARQLUpdateExecutable", UPDATE),
    ("describe", UPDATE),
    ("SPARQLDescribeExecutable", UPDATE),
];

/// AF node-expression terms the SHACL 1.2 vocabulary deprecates, each with the
/// 1.2 replacement that models it. ADR 0001 retains no superseded form.
pub(super) const SUPERSEDED: &[(&str, &str)] = &[
    ("this", "shnex:var \"focusNode\": ExpressionForm::Var"),
    (
        "filterShape",
        "shnex:filterShape: ExpressionForm::FilterShape",
    ),
    ("nodes", "shnex:nodes: ExpressionForm operands"),
    (
        "intersection",
        "shnex:intersection: ExpressionForm::Intersection",
    ),
    ("union", "shnex:concat: ExpressionForm::Concat"),
    ("minus", "shnex:remove: ExpressionForm::Remove"),
];

/// SHACL-JS terms, outside the scope by ADR 0001.
pub(super) const SHACL_JS: &[&str] = &[
    "js",
    "JSConstraint",
    "JSConstraint-js",
    "JSConstraintComponent",
    "JSExecutable",
    "JSFunction",
    "jsFunctionName",
    "jsLibrary",
    "JSLibrary",
    "jsLibraryURL",
    "JSRule",
    "JSTarget",
    "JSTargetType",
    "JSValidator",
];
