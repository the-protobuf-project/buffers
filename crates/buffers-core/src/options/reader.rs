//! Reading the buffers.v1 vocabulary off the options of an IR node.

use super::error::{OptionError, decode, option_bytes};
use super::model::*;
use super::vocab::{layout_of, transport_of, width_of};
use crate::pb::{self, annotations};
use kiln_abi::irv1::Opt;

/// Carries the option vocabulary of a generator into the annotation model:
/// the options of a node in, a plain struct out, the empty struct when the
/// option is absent.
pub trait AnnotationReader {
    /// Reads the options of a file.
    fn read_file(&self, opts: &[Opt]) -> Result<FileAnnotations, OptionError>;
    /// Reads the options of a message.
    fn read_message(&self, opts: &[Opt]) -> Result<MessageAnnotations, OptionError>;
    /// Reads the options of a field.
    fn read_field(&self, opts: &[Opt]) -> Result<FieldAnnotations, OptionError>;
    /// Reads the options of an enum.
    fn read_enum(&self, opts: &[Opt]) -> Result<EnumAnnotations, OptionError>;
    /// Reads the options of an enum value.
    fn read_enum_value(&self, opts: &[Opt]) -> Result<EnumValueAnnotations, OptionError>;
    /// Reads the options of a oneof.
    fn read_oneof(&self, opts: &[Opt]) -> Result<OneofAnnotations, OptionError>;
    /// Reads the options of a service.
    fn read_service(&self, opts: &[Opt]) -> Result<ServiceAnnotations, OptionError>;
    /// Reads the options of a method.
    fn read_method(&self, opts: &[Opt]) -> Result<MethodAnnotations, OptionError>;
}

/// Reads nothing, which is a complete behaviour: every name is derived, every
/// slot comes from the field number and the ledger, every layout is evolvable.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoAnnotations;

impl AnnotationReader for NoAnnotations {
    fn read_file(&self, _: &[Opt]) -> Result<FileAnnotations, OptionError> {
        Ok(FileAnnotations::default())
    }
    fn read_message(&self, _: &[Opt]) -> Result<MessageAnnotations, OptionError> {
        Ok(MessageAnnotations::default())
    }
    fn read_field(&self, _: &[Opt]) -> Result<FieldAnnotations, OptionError> {
        Ok(FieldAnnotations::default())
    }
    fn read_enum(&self, _: &[Opt]) -> Result<EnumAnnotations, OptionError> {
        Ok(EnumAnnotations::default())
    }
    fn read_enum_value(&self, _: &[Opt]) -> Result<EnumValueAnnotations, OptionError> {
        Ok(EnumValueAnnotations::default())
    }
    fn read_oneof(&self, _: &[Opt]) -> Result<OneofAnnotations, OptionError> {
        Ok(OneofAnnotations::default())
    }
    fn read_service(&self, _: &[Opt]) -> Result<ServiceAnnotations, OptionError> {
        Ok(ServiceAnnotations::default())
    }
    fn read_method(&self, _: &[Opt]) -> Result<MethodAnnotations, OptionError> {
        Ok(MethodAnnotations::default())
    }
}

/// Reads buffers.v1 by the numbers of its extensions, 53000 to 53007.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reader;

/// Decodes the option with the number, or the empty message when there is none.
fn get<M: kiln_abi::prost::Message + Default>(opts: &[Opt], number: i32) -> Result<M, OptionError> {
    option_bytes(opts, number).map_or_else(|| Ok(M::default()), |b| decode(&b))
}

/// Decodes the bytes of a `(buffers.v1.oneof)` option, which the IR does not
/// carry.
pub fn oneof_from_bytes(bytes: &[u8]) -> Result<OneofAnnotations, OptionError> {
    let o: pb::OneofOptions = decode(bytes)?;
    Ok(OneofAnnotations {
        union_name: o.union_type,
        skip: o.skip,
    })
}

impl AnnotationReader for Reader {
    fn read_file(&self, opts: &[Opt]) -> Result<FileAnnotations, OptionError> {
        let o: pb::FileOptions = get(opts, annotations::FILE)?;
        Ok(FileAnnotations {
            namespace: o.namespace,
            ros_package: o.ros_package,
            jvm_package: o.jvm_package,
            capnp_id: o.capnp_id,
            identifier: o.file_id,
            extension: o.file_extension,
            includes: o.fbs_include,
        })
    }

    fn read_message(&self, opts: &[Opt]) -> Result<MessageAnnotations, OptionError> {
        let o: pb::MessageOptions = get(opts, annotations::MESSAGE)?;
        Ok(MessageAnnotations {
            layout: layout_of(o.layout),
            capnp_id: o.capnp_id,
            ros_name: o.ros_type,
            targets: o.targets,
            skip: o.skip,
            original_order: o.fbs_original_order,
            fbs_root: o.fbs_root,
        })
    }

    fn read_field(&self, opts: &[Opt]) -> Result<FieldAnnotations, OptionError> {
        let o: pb::FieldOptions = get(opts, annotations::FIELD)?;
        Ok(FieldAnnotations {
            ordinal: o.ordinal,
            skip: o.skip,
            key: o.key,
            shared: o.shared,
            max_len: o.max_len,
            fixed_len: o.fixed_len,
            ros_default: o.ros_default,
            capnp_group: o.capnp_group,
            targets: o.targets,
        })
    }

    fn read_enum(&self, opts: &[Opt]) -> Result<EnumAnnotations, OptionError> {
        let o: pb::EnumOptions = get(opts, annotations::ENUMERATION)?;
        Ok(EnumAnnotations {
            underlying: width_of(o.underlying),
            bit_flags: o.bit_flags,
            skip: o.skip,
        })
    }

    fn read_enum_value(&self, opts: &[Opt]) -> Result<EnumValueAnnotations, OptionError> {
        let o: pb::EnumValueOptions = get(opts, annotations::ENUM_VALUE)?;
        Ok(EnumValueAnnotations {
            ordinal: o.ordinal,
            skip: o.skip,
        })
    }

    fn read_oneof(&self, opts: &[Opt]) -> Result<OneofAnnotations, OptionError> {
        let o: pb::OneofOptions = get(opts, annotations::ONEOF)?;
        Ok(OneofAnnotations {
            union_name: o.union_type,
            skip: o.skip,
        })
    }

    fn read_service(&self, opts: &[Opt]) -> Result<ServiceAnnotations, OptionError> {
        let o: pb::ServiceOptions = get(opts, annotations::SERVICE)?;
        Ok(ServiceAnnotations {
            capnp_id: o.capnp_id,
            targets: o.targets,
            skip: o.skip,
            capnp_interface: o.capnp_interface,
            ros_service: o.ros_service,
            erpc_id: o.erpc_id,
        })
    }

    fn read_method(&self, opts: &[Opt]) -> Result<MethodAnnotations, OptionError> {
        let o: pb::MethodOptions = get(opts, annotations::METHOD)?;
        Ok(MethodAnnotations {
            ordinal: o.ordinal,
            ros_name: o.ros_type,
            targets: o.targets,
            skip: o.skip,
            transport: transport_of(o.transport),
            topic: o.topic,
        })
    }
}
