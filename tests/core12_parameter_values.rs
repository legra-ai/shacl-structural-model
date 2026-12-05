//! SHACL 1.2 Core, 4 December 2026: type alternatives and pair paths.

use serde::{Deserialize, Serialize};
use shacl_structural_model::{
    Component, NamedOrList, NodeKind, NodeKindParameter, NodeShape, ShaclPath,
};

type Constraint = Component<String, u64, String, String, String>;

fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(value: &T) {
    let json = serde_json::to_vec(value).unwrap();
    assert_eq!(&serde_json::from_slice::<T>(&json).unwrap(), value);
    let binary = postcard::to_allocvec(value).unwrap();
    assert_eq!(&postcard::from_bytes::<T>(&binary).unwrap(), value);
}

#[test]
fn list_parameters_survive_nested_json_and_binary_round_trips() {
    let shape = NodeShape::<String, u64, String, String, String>::new("shape".to_owned())
        .with_component(Component::Class(NamedOrList::List(vec![
            "Cat".to_owned(),
            "Dog".to_owned(),
        ])))
        .with_component(Component::Datatype(NamedOrList::List(vec![
            "string".to_owned(),
            "langString".to_owned(),
        ])))
        .with_component(Component::NodeKind(
            NodeKindParameter::try_list(vec![NodeKind::Iri, NodeKind::BlankNode]).unwrap(),
        ))
        .with_component(Component::Equals(ShaclPath::Sequence(vec![
            ShaclPath::Predicate("parent".to_owned()),
            ShaclPath::Predicate("name".to_owned()),
        ])))
        .with_component(Component::Disjoint(ShaclPath::Inverse(Box::new(
            ShaclPath::Predicate("friend".to_owned()),
        ))));
    roundtrip(&shape);
    assert_eq!(shape.components[0].kind_name(), "class");
    assert_eq!(shape.components[0].display_value(), "(Cat, Dog)");
    assert_eq!(shape.components[1].display_value(), "(string, langString)");
    assert_eq!(shape.components[2].display_value(), "[Iri, BlankNode]");
}

#[test]
fn single_and_singleton_list_forms_stay_distinct() {
    let single: Constraint = Component::Datatype(NamedOrList::One("string".to_owned()));
    let list: Constraint = Component::Datatype(NamedOrList::List(vec!["string".to_owned()]));
    assert_ne!(single, list);
    assert_ne!(
        serde_json::to_vec(&single).unwrap(),
        serde_json::to_vec(&list).unwrap()
    );
    roundtrip(&single);
    roundtrip(&list);
    let single = NodeKindParameter::new(NodeKind::IriOrLiteral);
    assert!(!single.is_list());
    assert_eq!(
        single.iter().copied().collect::<Vec<_>>(),
        [NodeKind::IriOrLiteral]
    );
    roundtrip(&single);
}

#[test]
fn node_kind_list_rejects_composite_kinds_at_construction_and_decode() {
    for invalid in [
        NodeKind::BlankNodeOrIri,
        NodeKind::BlankNodeOrLiteral,
        NodeKind::IriOrLiteral,
    ] {
        assert!(NodeKindParameter::try_list(vec![NodeKind::Iri, invalid]).is_err());
        let malformed = NamedOrList::List(vec![invalid]);
        let json = serde_json::to_vec(&malformed).unwrap();
        assert!(serde_json::from_slice::<NodeKindParameter>(&json).is_err());
        let binary = postcard::to_allocvec(&malformed).unwrap();
        assert!(postcard::from_bytes::<NodeKindParameter>(&binary).is_err());
    }
    for kind in [
        NodeKind::Iri,
        NodeKind::BlankNode,
        NodeKind::Literal,
        NodeKind::TripleTerm,
    ] {
        roundtrip(&NodeKindParameter::try_list(vec![kind]).unwrap());
    }
}
