//! SHACL property shapes.

use iri_rfc3987::Iri;

use crate::{Component, NodeExpression, Severity, ShaclPath, ShaclRule, ShapeAnnotations, Target};

/// A SHACL property shape.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "Value: serde::Serialize, Count: serde::Serialize, Flags: serde::Serialize, Pattern: serde::Serialize, Named: serde::Serialize",
        deserialize = "Value: serde::Deserialize<'de>, Count: serde::Deserialize<'de>, Flags: serde::Deserialize<'de>, Pattern: serde::Deserialize<'de>, Named: serde::Deserialize<'de>"
    )
)]
pub struct PropertyShape<
    Value = crate::DefaultTerm,
    Count = Value,
    Flags = Value,
    Pattern = Value,
    Named = Iri<String>,
> {
    /// The IRI or blank node identifying this shape.
    pub id: Value,
    /// The property path.
    pub path: ShaclPath<Named>,
    /// The original path node, when retained for source/result identity.
    pub path_node: Option<Value>,
    /// Target declarations, which may also occur on property shapes.
    pub targets: Vec<Target<Value, Named>>,
    /// Constraint components applied to value nodes.
    pub components: Vec<Component<Value, Count, Flags, Pattern, Named>>,
    /// IRI or blank-node references to nested property shapes.
    pub property_shapes: Vec<Value>,
    /// `sh:condition` shape references (Core WD 26 November 2026, section 3.1.7).
    /// Consumers check every condition against the focus node, including for
    /// property shapes. These are declarations, not evaluation results.
    pub conditions: Vec<Value>,
    /// The `sh:deactivated` node expression (SHACL 1.2 Core, Working Draft 16
    /// November 2026, section 3.1.6). `None` when absent; the consumer
    /// evaluates the expression, whose only output node must be `true` or `false`.
    pub deactivated: Option<NodeExpression<Value, Named>>,
    /// The severity for results from this shape.
    pub severity: Severity,
    /// RDF `sh:name` literals, including any language tags.
    pub names: Vec<Value>,
    /// RDF `sh:description` literals, including any language tags.
    pub descriptions: Vec<Value>,
    /// The original numeric `sh:order` literal for display and rule ordering.
    pub order: Option<Value>,
    /// `sh:values` (SHACL 1.2 Core, Working Draft 16 November 2026, section
    /// 6.9.4.2): a node expression whose output nodes are added to the value nodes.
    pub values: Option<NodeExpression<Value, Named>>,
    /// `sh:defaultValue` (Core sections 5 and 6.9.4.2): a node expression used
    /// when the path and `sh:values` yield no value node.
    pub default_value: Option<NodeExpression<Value, Named>>,
    /// RDF `sh:message` literals, including any language tags.
    pub messages: Vec<Value>,
    /// Non-validating characteristics (Core section 6.11).
    pub annotations: ShapeAnnotations<Value, Named>,
    /// SHACL-AF rules attached to this shape.
    pub rules: Vec<ShaclRule<Value, Named>>,
    /// The `sh:group` reference to a `PropertyGroup` (Core section 6.11.8).
    pub group: Option<Value>,
}

impl<Value, Count, Flags, Pattern, Named> PropertyShape<Value, Count, Flags, Pattern, Named> {
    /// Create an empty property shape with an IRI or blank-node term and path.
    #[must_use]
    pub fn new(id: Value, path: ShaclPath<Named>) -> Self {
        Self {
            id,
            path,
            path_node: None,
            targets: Vec::new(),
            components: Vec::new(),
            property_shapes: Vec::new(),
            conditions: Vec::new(),
            deactivated: None,
            severity: Severity::default(),
            names: Vec::new(),
            descriptions: Vec::new(),
            order: None,
            values: None,
            default_value: None,
            messages: Vec::new(),
            annotations: ShapeAnnotations::new(),
            rules: Vec::new(),
            group: None,
        }
    }

    /// Add a `sh:condition` reference, retaining its caller-owned RDF identity.
    #[must_use]
    pub fn with_condition(mut self, condition: Value) -> Self {
        self.conditions.push(condition);
        self
    }

    /// Add a constraint component.
    #[must_use]
    pub fn with_component(
        mut self,
        component: Component<Value, Count, Flags, Pattern, Named>,
    ) -> Self {
        self.components.push(component);
        self
    }

    /// Add a nested property-shape reference.
    #[must_use]
    pub fn with_property_shape(mut self, shape: Value) -> Self {
        self.property_shapes.push(shape);
        self
    }

    /// Set the `sh:deactivated` node expression. A Core constant is
    /// `NodeExpression::constant` of a boolean literal.
    #[must_use]
    pub fn with_deactivated(mut self, deactivated: NodeExpression<Value, Named>) -> Self {
        self.deactivated = Some(deactivated);
        self
    }

    /// Set the non-validating characteristics (Core section 6.11).
    #[must_use]
    pub fn with_annotations(mut self, annotations: ShapeAnnotations<Value, Named>) -> Self {
        self.annotations = annotations;
        self
    }

    /// Set the severity level.
    #[must_use]
    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    /// Add an RDF name literal.
    #[must_use]
    pub fn with_name(mut self, name: Value) -> Self {
        self.names.push(name);
        self
    }

    /// Add an RDF description literal.
    #[must_use]
    pub fn with_description(mut self, description: Value) -> Self {
        self.descriptions.push(description);
        self
    }

    /// Set the original numeric ordering literal.
    #[must_use]
    pub fn with_order(mut self, order: Value) -> Self {
        self.order = Some(order);
        self
    }

    /// Set the `sh:values` node expression.
    #[must_use]
    pub fn with_values(mut self, values: NodeExpression<Value, Named>) -> Self {
        self.values = Some(values);
        self
    }

    /// Set the `sh:defaultValue` node expression.
    #[must_use]
    pub fn with_default_value(mut self, value: NodeExpression<Value, Named>) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Add a custom validation message.
    #[must_use]
    pub fn with_message(mut self, message: Value) -> Self {
        self.messages.push(message);
        self
    }

    /// Add a target declaration.
    #[must_use]
    pub fn with_target(mut self, target: Target<Value, Named>) -> Self {
        self.targets.push(target);
        self
    }

    /// Attach a rule declaration.
    #[must_use]
    pub fn with_rule(mut self, rule: ShaclRule<Value, Named>) -> Self {
        self.rules.push(rule);
        self
    }

    /// Set the `sh:group` reference.
    #[must_use]
    pub fn with_group(mut self, group: Value) -> Self {
        self.group = Some(group);
        self
    }

    /// Return a display string for the property path.
    #[must_use]
    pub fn path_display(&self) -> String
    where
        Named: AsRef<str>,
    {
        self.path.to_string()
    }
}
