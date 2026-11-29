//! Conditional shapes, SHACL 1.2 Core WD 26 November 2026, section 3.1.7.

#[path = "support/golden.rs"]
mod golden;

use rdf_structural_model::BlankNodeId;
use shacl_structural_model::{DefaultTerm, NodeShape, PropertyShape, ShaclPath};

fn blank(label: &str) -> DefaultTerm {
    DefaultTerm::BlankNode(
        BlankNodeId::try_new("urn:shapes".parse().unwrap(), label.to_owned()).unwrap(),
    )
}

#[test]
fn node_and_property_conditions_preserve_all_shape_references() {
    let conditions = [
        blank("eligible"),
        DefaultTerm::Iri("urn:condition".parse().unwrap()),
    ];
    let node: NodeShape = NodeShape::new(blank("node"))
        .with_condition(conditions[0].clone())
        .with_condition(conditions[1].clone());
    let property: PropertyShape = PropertyShape::new(
        blank("property"),
        ShaclPath::Predicate("urn:path".parse().unwrap()),
    )
    .with_condition(conditions[0].clone())
    .with_condition(conditions[1].clone());
    assert_eq!(node.conditions, conditions);
    assert_eq!(property.conditions, conditions);
    golden::round_trip(&node);
    golden::round_trip(&property);
    golden::assert_golden("core12_shape_conditions", &(node, property));
}

#[test]
fn absent_conditions_are_empty_and_do_not_require_traits_on_handles() {
    struct Handle;
    let node = NodeShape::<Handle>::new(Handle);
    let property =
        PropertyShape::<Handle>::new(Handle, ShaclPath::Predicate("urn:path".parse().unwrap()));
    assert!(node.conditions.is_empty());
    assert!(property.conditions.is_empty());
    let node = node.with_condition(Handle);
    let property = property.with_condition(Handle);
    assert_eq!(node.conditions.len(), 1);
    assert_eq!(property.conditions.len(), 1);
}
