//! A consumer must share RDF terms and checked IRIs with SHACL.
//!
//! Absolute IRIs require explicit checked construction, including when they
//! enter SHACL through a shared RDF term or a named predicate role.
//!
//! ```compile_fail
//! use iri_rfc3987::Iri;
//! use shacl_structural_model::DefaultTerm;
//! let iri: Iri<String> = Default::default();
//! let _: DefaultTerm = DefaultTerm::iri(iri);
//! ```
//!
//! ```compile_fail
//! use iri_rfc3987::Iri;
//! use shacl_structural_model::ShaclPath;
//! let iri: Iri<&str> = Default::default();
//! let _: ShaclPath<Iri<&str>> = ShaclPath::Predicate(iri);
//! ```

#[cfg(test)]
mod tests {
    use iri_rfc3987::{Iri, IriRef};
    use rdf_structural_model::{Literal, Term};
    use shacl_structural_model::{Component, DefaultTerm, NodeShape, ShaclPath, Target};

    #[test]
    fn checked_absolute_iri_rejects_empty_input() {
        assert!(Iri::parse("").is_err());
        assert!(Iri::parse_owned(String::new()).is_err());
    }

    #[test]
    fn empty_reference_default_remains_valid() {
        let owned: IriRef<String> = Default::default();
        let borrowed: IriRef<&str> = Default::default();
        assert_eq!(owned.as_str(), "");
        assert_eq!(borrowed.as_str(), "");
        assert!(IriRef::parse(owned.as_str()).is_ok());
    }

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
