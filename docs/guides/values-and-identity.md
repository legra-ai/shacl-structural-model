---
title: Values and identity
permalink: /values-and-identity/
nav_order: 3
grapharch:
  subject: urn:shacl-structural-model:guide:values-and-identity
---

# Values and identity

Choose term representations according to the work your application owns.
The structural model does not require an RDF-store dependency or conversion of
every term to an allocated string.

| Generic role | Meaning | Default |
| --- | --- | --- |
| `Value` | RDF-valued identifiers, references, literals, messages and expression values | `rdf_structural_model::Term` |
| `Count` | Count and length parameters, including a caller's compiled summary | `Value` |
| `Flags` | Regex flag values or caller-defined compiled flags | `Value` |
| `Pattern` | Regex pattern values or caller-defined compiled patterns | `Value` |
| `Named` | Predicates, datatypes, class IRIs and other named-only roles | `iri_rfc3987::Iri<String>` |

## Independent caller-owned roles

RDF-valued fields default to `rdf_structural_model::Term`. Applications can instead use
`oxrdf::Term`, references to their existing terms, or opaque term handles.
Construction has no `Clone`, `Debug`, or Serde bounds; those traits are required
only when calling the corresponding operations. IRIs in IRI-only roles, such
as predicates and datatypes, default to `iri_rfc3987::Iri<String>`. The independent
`Named` parameter accepts a caller-owned named-node type when programmatic RDF
terms preserve relative or otherwise non-RFC lexical values. This does not
relax the default IRI parser or accept arbitrary RDF values in named roles.

```rust
use shacl_structural_model::Component;

let constraint: Component<String> = Component::Pattern {
    pattern: "^[A-Z]".to_owned(),
    flags: Some("i".to_owned()),
};

assert_eq!(constraint.kind_name(), "pattern");
```

Count and length parameters preserve the caller's RDF value type, including
signed and arbitrary-size integers. `Component<Value, Count>`,
`NodeShape<Value, Count>`, `PropertyShape<Value, Count>`, and parameterized
declarations also accept a separate compiled count type; `Count` defaults to
`Value`. The model does not parse lexical forms, impose a `u64` limit, or read
literal payloads. Order values stay as RDF terms, independently of `Count`.

Regex flag parameters likewise retain `Value` by default. The independent
third generic `Flags` is available on components, shapes, parameters, custom
components, target types and functions. An engine can retain an opaque RDF
reference beside its bounded compiled flags without materializing the original
string. Pattern parameters also retain `Value` by default, with an independent
fourth generic `Pattern` for compiled representations. For example,
`Component<Value, Count, Flags, Pattern>` allows four different types. Both
representations propagate through all declarations containing constraints.
The model does not parse regex syntax, compile patterns, or read payloads.
Consumers own compilation, resource accounting, and validation of RDF metadata.

Named roles use the fifth generic on components, shapes, parameters, custom
components, target types and functions. Paths use `ShaclPath<Named>`, and targets,
expressions, rules and parameter values propagate the same named type separately
from `Value`. Construction does not require conversion, cloning, display or
Serde traits. Display alone requires `Named: AsRef<str>`. Serialization and
checked loading use the selected named type's Serde contract; the strict
`Iri<String>` default continues to reject relative and invalid IRI strings.
Severity retains its independent checked IRI contract.

## Checked values, errors and ordering

`sh:languageIn` members are `LanguageTag` values. `LanguageTag::try_new`
checks RFC 4647 basic language-range syntax, including `*`, rather than RFC 5646
language-tag syntax. Serde decoding applies the same check, so a malformed range cannot be loaded from JSON
or Postcard. Spelling is preserved; equality, hashing and ordering ignore ASCII
case.

```rust
use shacl_structural_model::{Component, LanguageTag, LexicalRole, StructuralModelError};

let languages = ["en", "nl-BE"].map(|tag| LanguageTag::try_new(tag).unwrap());
let constraint: Component<String> = Component::LanguageIn(languages.to_vec());
assert_eq!(constraint.display_value(), "en, nl-BE");
assert_eq!(
    LanguageTag::try_new("en_US"),
    Err(StructuralModelError::InvalidSyntax {
        lexical: "en_US".to_owned(),
        expected: LexicalRole::LanguageTag,
    })
);
```

`StructuralModelError` reports the offending lexical value with the
`LexicalRole` it was supplied for: `UnknownTerm` for a well-formed value outside
a closed vocabulary (an unknown `sh:nodeKind` IRI) and `InvalidSyntax` for a
malformed value (a severity that is not an absolute IRI, a malformed tag).

The structural value types implement `PartialOrd` and `Ord` whenever their
generic parameters do, so consumers can sort shapes, components, paths,
targets, expressions and rules canonically. The default
`rdf_structural_model::Term` has no order, so canonical sorting needs an
ordered caller term type. `Severity` orders from most to least severe:
`Violation < Warning < Info < Debug < Trace`, followed by application-defined severities in IRI
order. The `inference` declarations retain RDF literals and subjects, which are
unordered, and so remain unordered.

Every `sh:` IRI the model decodes or encodes is a documented constant in the
`vocabulary` module, such as `vocabulary::VIOLATION` and `vocabulary::IRI`.


## Keep identity separate from interpretation

Blank nodes have a caller-assigned scope IRI. Reuse a scope for deliberately
shared identities and choose distinct scopes for independent imports. Literal
lexical text, datatype, language and direction metadata remain part of the
retained RDF value. Numeric interpretation does not replace that identity.

Opaque handles can be useful when a storage adapter owns identity and literal
payloads. They do not transfer validation responsibility to this crate: the
consumer still checks whether a handle denotes the RDF role required by a
particular shape field.
