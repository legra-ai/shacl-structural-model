#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

//! Typed structural values for SHACL shapes without an RDF-store dependency.

mod annotation;
mod component;
mod custom_component;
mod deactivation;
mod decode;
mod error;
mod function;
pub mod graph;
pub mod inference;
mod language_tag;
mod local_name;
mod node_expression;
mod node_kind;
mod node_kind_parameter;
mod node_shape;
mod parameter;
mod path;
mod property_shape;
mod rule;
mod severity;
mod sparql;
mod target;
pub mod vocabulary;

pub use annotation::{CodeIdentifier, Intent, PropertyGroup, ShapeAnnotations};
pub use component::{Closedness, Component, NamedOrList};
pub use custom_component::{CustomConstraint, CustomConstraintComponent};
pub use deactivation::ConstraintDeactivation;
pub use decode::DecodeLimits;
pub use error::{LexicalRole, StructuralModelError};
pub use function::ShaclFunction;
pub use language_tag::LanguageTag;
pub use local_name::local_name;
pub use node_expression::{
    Aggregate, ArgumentKey, ConstantList, DecodedChild, ExpressionConstraint, ExpressionError,
    ExpressionForm, ExpressionFunction, FunctionName, IfBranches, NODE_EXPRESSIONS_DRAFT,
    NamedArgument, NodeExpression, OutputContract, ParameterStyle, SPARQL_DRAFT,
    SparqlExpressionText, SparqlFunction, VariableName,
};
pub use node_kind::NodeKind;
pub use node_kind_parameter::NodeKindParameter;
pub use node_shape::CORE_DRAFT;
pub use node_shape::NodeShape;
pub use parameter::{Parameter, ParameterValues};
pub use path::ShaclPath;
pub use property_shape::PropertyShape;
pub use rdf_structural_model::Term as DefaultTerm;
pub use rule::{RuleKind, ShaclRule, TripleRule};
pub use severity::Severity;
pub use sparql::{
    PrefixDeclaration, PrefixDeclarations, ResultAnnotation, SparqlConstraint, SparqlQuery,
    SparqlSelectOrAsk, SparqlValidator,
};
pub use target::{
    ClassDeclaration, CustomTarget, ExplicitShapeTarget, SparqlTarget, SparqlTargetType, Target,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_term_component_is_available() {
        let component: Component = Component::HasValue(DefaultTerm::literal(
            rdf_structural_model::Literal::string("value"),
        ));
        assert_eq!(component.kind_name(), "hasValue");
    }

    #[test]
    fn caller_value_type_can_be_used() {
        let component: Component<String> = Component::HasValue("value".to_owned());
        assert_eq!(component.kind_name(), "hasValue");
    }

    /// ```
    /// use iri_rfc3987::Iri;
    /// use rdf_structural_model::Term;
    /// use shacl_structural_model::{Component, NamedOrList, NodeShape, ShaclPath, Target};
    ///
    /// type Value = Term<&'static str>;
    /// type Shape = NodeShape<Value, Value, Value, Value, Iri<&'static str>>;
    /// let person = Iri::parse("https://example.org/Person").expect("valid IRI");
    /// let shape = Shape::new(Term::iri(Iri::parse("https://example.org/PersonShape").unwrap()))
    ///     .with_target(Target::Class(person.clone()))
    ///     .with_component(Component::Class(NamedOrList::One(person)));
    ///
    /// assert_eq!(shape.components[0].kind_name(), "class");
    /// assert_eq!(ShaclPath::Predicate(Iri::parse("https://example.org/name").unwrap()).to_string(), "name");
    /// ```
    #[test]
    fn doctest_anchor() {}
}

#[cfg(doctest)]
mod documentation_tests;
