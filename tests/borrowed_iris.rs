//! Borrowed IRI bytes survive construction and nested declaration ownership.

use iri_rfc3987::Iri;
use rdf_structural_model::Term;
use shacl_structural_model::{
    Component, CustomConstraintComponent, NamedOrList, NodeShape, PropertyShape, ResultAnnotation,
    ShaclPath, SparqlConstraint, SparqlQuery, SparqlSelectOrAsk, SparqlValidator, Target,
};

type BorrowedNode<'a> = NodeShape<Term<&'a str>, u64, &'a str, &'a str, Iri<&'a str>>;
type BorrowedProperty<'a> = PropertyShape<Term<&'a str>, u64, &'a str, &'a str, Iri<&'a str>>;

#[test]
fn static_shape_names_and_values_keep_the_original_bytes() {
    const PERSON: &str = "https://example.org/Person";
    const NAME: &str = "https://example.org/name";
    let person = Iri::parse(PERSON).unwrap();
    let name = Iri::parse(NAME).unwrap();
    let property = BorrowedProperty::new(Term::iri(name), ShaclPath::Predicate(name))
        .with_component(Component::MinCount(1));
    let node = BorrowedNode::new(Term::iri(person))
        .with_target(Target::Class(person))
        .with_component(Component::Class(NamedOrList::One(person)));
    let cloned = node.clone();
    assert_eq!(
        cloned.target_class_iris().next().unwrap().as_str().as_ptr(),
        PERSON.as_ptr()
    );
    let Term::Iri(id) = cloned.id else {
        panic!("IRI identity expected")
    };
    assert_eq!(id.as_str().as_ptr(), PERSON.as_ptr());
    let ShaclPath::Predicate(predicate) = property.path else {
        panic!("predicate expected")
    };
    assert_eq!(predicate.as_str().as_ptr(), NAME.as_ptr());
}

#[test]
fn annotations_and_all_validator_roles_keep_borrowed_names() {
    let storage = String::from("https://example.org/annotation");
    let property = Iri::parse(storage.as_str()).unwrap();
    let annotation = ResultAnnotation {
        id: "annotation",
        property,
        variable: None,
        values: vec!["value"],
    };
    let query = SparqlQuery::new("SELECT ?this WHERE {}");
    let mut constraint = SparqlConstraint::<&str, Iri<&str>>::new("constraint", query.clone());
    constraint.annotations.push(annotation.clone());
    let mut validator = SparqlValidator::new("validator", SparqlSelectOrAsk::Select(query));
    validator.annotations.push(annotation);
    let mut component =
        CustomConstraintComponent::<&str, u64, &str, &str, Iri<&str>>::new(property);
    component.validators.push(validator.clone());
    component.node_validators.push(validator.clone());
    component.property_validators.push(validator);
    assert_eq!(
        constraint.annotations[0].property.as_str().as_ptr(),
        storage.as_ptr()
    );
    for validator in component
        .validators
        .iter()
        .chain(&component.node_validators)
        .chain(&component.property_validators)
    {
        assert_eq!(
            validator.annotations[0].property.as_str().as_ptr(),
            storage.as_ptr()
        );
    }
    // Borrowed names still serialize using the same lexical IRI representation.
    let encoded = serde_json::to_string(&constraint).unwrap();
    let decoded: SparqlConstraint<String> = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.annotations[0].property.as_str(), storage);
}
