//! `sh:` report terms that the separate `shacl-report-model` crate represents.
//!
//! Validation reports, results and processing provenance are values a
//! validator produces from a run, not shapes-graph declarations, so they live
//! in <https://github.com/legra-ai/shacl-report-model> rather than here.

/// Each report term with the `shacl-report-model` type that represents it.
pub(super) const REPORT_MODEL: &[(&str, &str)] = &[
    ("AbstractResult", "ValidationResult"),
    ("ValidationReport", "ValidationReport"),
    ("ValidationResult", "ValidationResult"),
    ("conforms", "ValidationReport::conforms"),
    ("result", "ValidationReport::results"),
    ("focusNode", "ValidationResult::focus_node"),
    ("resultPath", "ValidationResult::result_path"),
    ("resultSeverity", "ValidationResult::result_severity"),
    ("resultMessage", "ResultMessages"),
    ("sourceConstraint", "ValidationResult::source_constraint"),
    (
        "sourceConstraintComponent",
        "ValidationResult::source_constraint_component",
    ),
    ("sourceShape", "ValidationResult::source_shape"),
    ("value", "ValidationResult::value"),
    ("detail", "ValidationResult::details"),
    ("ShaclActivity", "ShaclActivity"),
    ("ShaclAgent", "ShaclAgent"),
    ("usedDataGraph", "UsedGraphRole::Data"),
    ("usedShapesGraph", "UsedGraphRole::Shapes"),
    ("usedRulesGraph", "UsedGraphRole::Rules"),
    ("conformsToShapesGraph", "ConformsToShapesGraph"),
    (
        "shapesGraphWellFormed",
        "ValidationReport::shapes_graph_well_formed",
    ),
    ("conformanceDisallows", "ConformanceDisallows"),
];
