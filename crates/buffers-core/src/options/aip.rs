//! The google.api reads of the walk: field_behavior (AIP-203), resource
//! (AIP-123) and resource_reference (AIP-124), from the bytes of IR options.
//!
//! kiln also lists these in members of its IR; these functions read the option
//! bytes for the case that a node carries them.

use super::error::{OptionError, decode, option_bytes, varints};
use super::model::Resource;
use super::vocab::Behavior;
use kiln_abi::irv1::Opt;
use kiln_abi::prost;

/// The extension number of `google.api.field_behavior`, a field option.
pub const FIELD_BEHAVIOR: i32 = 1052;
/// The extension number of `google.api.resource`, a message option.
pub const RESOURCE: i32 = 1053;
/// The extension number of `google.api.resource_reference`, a field option.
pub const RESOURCE_REFERENCE: i32 = 1055;

/// The fields of `google.api.ResourceDescriptor` that are read.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
struct ResourceDescriptor {
    #[prost(string, tag = "1")]
    r#type: String,
    #[prost(string, repeated, tag = "2")]
    pattern: Vec<String>,
    #[prost(string, tag = "5")]
    plural: String,
    #[prost(string, tag = "6")]
    singular: String,
}

/// The fields of `google.api.ResourceReference`.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
struct ResourceReference {
    #[prost(string, tag = "1")]
    r#type: String,
    #[prost(string, tag = "2")]
    child_type: String,
}

/// Reads `google.api.field_behavior`. A value that is none of the eight
/// behaviors is left out; an option that is absent gives no behavior.
pub fn behaviors(opts: &[Opt]) -> Result<Vec<Behavior>, OptionError> {
    let mut out = Vec::new();
    for o in opts.iter().filter(|o| o.number == FIELD_BEHAVIOR) {
        out.extend(
            varints(&o.value)?
                .into_iter()
                .filter_map(|v| Behavior::from_api(v as i32)),
        );
    }
    Ok(out)
}

/// Reads `google.api.resource`, or `None` when the message declares none.
pub fn resource_of(opts: &[Opt]) -> Result<Option<Resource>, OptionError> {
    let Some(bytes) = option_bytes(opts, RESOURCE) else {
        return Ok(None);
    };
    let rd: ResourceDescriptor = decode(&bytes)?;
    Ok(Some(Resource {
        type_: rd.r#type,
        patterns: rd.pattern,
        singular: rd.singular,
        plural: rd.plural,
        name_field: String::new(),
    }))
}

/// Reads `google.api.resource_reference` as the type it names and whether that
/// is a `child_type`, which wins when both are set. A field that declares none
/// gives an empty type.
pub fn reference_of(opts: &[Opt]) -> Result<(String, bool), OptionError> {
    let Some(bytes) = option_bytes(opts, RESOURCE_REFERENCE) else {
        return Ok((String::new(), false));
    };
    let rr: ResourceReference = decode(&bytes)?;
    if rr.child_type.is_empty() {
        Ok((rr.r#type, false))
    } else {
        Ok((rr.child_type, true))
    }
}
