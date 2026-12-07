//! A consumer must share RDF terms and checked IRIs with SHACL.

#[cfg(test)]
mod tests {
    use iri_rfc3987::Iri;
    use rdf_structural_model::{Literal, Term};
    use shacl_structural_model::{Component, DefaultTerm, NodeShape, ShaclPath, Target};

    #[test]
    fn shared_terms_and_named_roles_have_one_type_identity() {
        let class = Iri::parse_owned("urn:consumer:Class".to_owned()).unwrap();
        let identifier: Term = Term::iri(class.clone());
        let shared: DefaultTerm = identifier.clone();
        let shape = NodeShape::<Term>::new(shared)
            .with_target(Target::Class(class));
        assert_eq!(shape.id, identifier);
        let path: ShaclPath = ShaclPath::Predicate(
            Iri::parse_owned("urn:consumer:property".to_owned()).unwrap(),
        );
        assert!(matches!(path, ShaclPath::Predicate(_)));
        let component: Component = Component::HasValue(Term::literal(Literal::string("value")));
        assert_eq!(component.kind_name(), "hasValue");
    }
}
