//! Value-range, string-based, property-pair and `sh:in` constraint components
//! from SHACL 1.2 Core, Working Draft 16 November 2026 (sections 4.3.1–4.3.4,
//! 4.4.5, 4.5.3, 4.5.4 and 4.8.3).

use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, Literal};
use serde::{Deserialize, Serialize};
use shacl_structural_model::{Component, DefaultTerm, PropertyShape, ShaclPath};

type Constraint = Component;

const XSD_DECIMAL: &str = "http://www.w3.org/2001/XMLSchema#decimal";
const XSD_DATE: &str = "http://www.w3.org/2001/XMLSchema#date";

fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(value: &T) {
    let json = serde_json::to_vec(value).unwrap();
    assert_eq!(&serde_json::from_slice::<T>(&json).unwrap(), value);
    let binary = postcard::to_allocvec(value).unwrap();
    assert_eq!(&postcard::from_bytes::<T>(&binary).unwrap(), value);
}

fn iri(local: &str) -> Iri<String> {
    format!("https://example.org/{local}").parse().unwrap()
}

fn typed(lexical: &str, datatype: &str) -> DefaultTerm {
    DefaultTerm::literal(Literal::typed(lexical, datatype.parse().unwrap()).unwrap())
}

fn blank(label: &str) -> DefaultTerm {
    DefaultTerm::BlankNode(
        BlankNodeId::try_new("urn:shapes".parse().unwrap(), label.to_owned()).unwrap(),
    )
}

fn property(components: Vec<Component>) -> PropertyShape {
    let mut shape = PropertyShape::new(blank("property"), ShaclPath::Predicate(iri("value")));
    shape.components = components;
    shape
}

#[test]
fn value_range_bounds_keep_their_lexical_literals_and_kind() {
    let decimal = typed("0010.50", XSD_DECIMAL);
    let date = typed("2026-12-18", XSD_DATE);
    let cases: [(Component, &str); 4] = [
        (Component::MinExclusive(decimal.clone()), "minExclusive"),
        (Component::MinInclusive(date.clone()), "minInclusive"),
        (Component::MaxExclusive(date.clone()), "maxExclusive"),
        (Component::MaxInclusive(decimal.clone()), "maxInclusive"),
    ];
    for (component, kind) in &cases {
        assert_eq!(component.kind_name(), *kind);
        roundtrip(component);
    }
    assert_eq!(cases[0].0.display_value(), format!("{decimal:?}"));
    assert_ne!(
        Constraint::MinExclusive(decimal.clone()),
        Component::MinInclusive(decimal.clone())
    );
    assert_ne!(
        Constraint::MinInclusive(decimal),
        Component::MinInclusive(typed("10.5", XSD_DECIMAL))
    );
    roundtrip(&property(
        cases.into_iter().map(|(component, _)| component).collect(),
    ));
}

#[test]
fn unique_lang_keeps_both_booleans() {
    for unique in [true, false] {
        let component: Component = Component::UniqueLang(unique);
        assert_eq!(component.kind_name(), "uniqueLang");
        assert_eq!(component.display_value(), unique.to_string());
        roundtrip(&component);
        roundtrip(&property(vec![component]));
    }
    assert_ne!(
        Component::<DefaultTerm>::UniqueLang(true),
        Component::UniqueLang(false)
    );
}

#[test]
fn property_pair_comparisons_keep_predicate_and_complex_paths() {
    let paths = [
        ShaclPath::Predicate(iri("end")),
        ShaclPath::Sequence(vec![
            ShaclPath::Predicate(iri("period")),
            ShaclPath::Inverse(Box::new(ShaclPath::Predicate(iri("starts")))),
        ]),
    ];
    for path in paths {
        let less: Component = Component::LessThan(path.clone());
        let less_or_equal: Component = Component::LessThanOrEquals(path.clone());
        assert_eq!(less.kind_name(), "lessThan");
        assert_eq!(less_or_equal.kind_name(), "lessThanOrEquals");
        assert_eq!(less.display_value(), path.to_string());
        assert_eq!(less_or_equal.display_value(), path.to_string());
        assert_ne!(less, less_or_equal);
        roundtrip(&less);
        roundtrip(&less_or_equal);
        roundtrip(&property(vec![less, less_or_equal]));
    }
}

#[test]
fn in_keeps_member_order_duplicates_mixed_terms_and_the_empty_list() {
    let members = vec![
        typed("2", XSD_DECIMAL),
        DefaultTerm::iri(iri("Red")),
        blank("member"),
        DefaultTerm::literal(Literal::string("red")),
        typed("2", XSD_DECIMAL),
    ];
    let component: Component = Component::In(members.clone());
    assert_eq!(component.kind_name(), "in");
    roundtrip(&component);
    let Component::In(decoded) =
        postcard::from_bytes::<Component>(&postcard::to_allocvec(&component).unwrap()).unwrap()
    else {
        panic!("sh:in decoded as another component");
    };
    assert_eq!(decoded, members);
    let mut reversed = members;
    reversed.reverse();
    assert_ne!(component, Component::In(reversed));
    roundtrip(&Component::<DefaultTerm>::In(Vec::new()));
    roundtrip(&property(vec![component]));
}
