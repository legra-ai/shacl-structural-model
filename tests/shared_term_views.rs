//! The default SHACL values compose with shared allocation-free RDF views.

use iri_rfc3987::Iri;
use rdf_structural_model::{LanguageTag, Literal, TermView};
use shacl_structural_model::{DefaultTerm, NodeShape};

#[test]
fn shape_values_project_the_original_shared_term_payloads() {
    let mut shape: NodeShape = NodeShape::new(DefaultTerm::iri(
        Iri::parse("urn:example:shape").unwrap().into(),
    ));
    shape
        .messages
        .push(DefaultTerm::literal(Literal::language_tagged(
            "Example message",
            LanguageTag::try_new("eN-gB".to_owned()).unwrap(),
        )));

    let TermView::Iri(id) = shape.id.view() else {
        panic!("shape identity changed category");
    };
    let DefaultTerm::Iri(original_id) = &shape.id else {
        unreachable!();
    };
    assert_eq!(id.as_str().as_ptr(), original_id.as_str().as_ptr());

    let TermView::Literal(message) = shape.messages[0].view() else {
        panic!("message changed category");
    };
    let DefaultTerm::Literal(original) = &shape.messages[0] else {
        unreachable!();
    };
    assert_eq!(message.lexical().as_ptr(), original.lexical().as_ptr());
    assert_eq!(message.metadata(), &original.metadata().as_ref());

    let encoded = serde_json::to_string(&shape).unwrap();
    let decoded: NodeShape = serde_json::from_str(&encoded).unwrap();
    assert_eq!(shape, decoded);
}
