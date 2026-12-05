//! Compile the Rust examples in the packaged public guides.

#[doc = include_str!("../docs/guides/getting-started.md")]
mod getting_started {}

#[doc = include_str!("../docs/guides/node-expressions.md")]
mod node_expressions {}

#[doc = include_str!("../docs/guides/serialization-and-integration.md")]
mod serialization_and_integration {}

#[doc = include_str!("../docs/guides/shapes-and-constraints.md")]
mod shapes_and_constraints {}

#[doc = include_str!("../docs/guides/sparql-and-af.md")]
mod sparql_and_af {}

#[doc = include_str!("../docs/guides/values-and-identity.md")]
mod values_and_identity {}
