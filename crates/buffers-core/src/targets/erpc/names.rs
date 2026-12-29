//! The names in the file: the package is part of every one, and a word that C,
//! Python, Java or eRPC keeps for itself gets an underscore.
//!
//! eRPC has one space of names for the types, the enum values, the services and the
//! methods of a program, and the generated C has one for the whole firmware. A name
//! that had its package only when two clash would change when a second one arrives,
//! so every name has it, as in nanopb.

use std::collections::BTreeMap;

/// The words of the eRPC language, and those that erpcgen refuses or that do not
/// compile as a member in one of the languages it writes.
const RESERVED: &str = "\
    program const import enum struct union switch case default optional byref type \
    interface version in out inout async oneway list ref true false void \
    if else break int float char double long short for while do goto auto signed extern \
    register unsigned return continue sizeof typedef volatile bool static inline restrict \
    int8_t int16_t int32_t int64_t uint8_t uint16_t uint32_t uint64_t \
    asm catch class const_cast delete dynamic_cast explicit friend mutable namespace new \
    operator private public protected reinterpret_cast static_cast template this throw try \
    typeid typename using virtual wchar_t char8_t char16_t char32_t nullptr constexpr \
    consteval constinit noexcept decltype static_assert thread_local alignas alignof export \
    concept requires co_await co_return co_yield and and_eq bitand bitor compl not not_eq or \
    or_eq xor xor_eq NULL EOF errno assert stdin stdout stderr \
    abstract synchronized boolean implements byte throws instanceof transient final finally \
    strictfp native super package extends null \
    None True False as await def del elif except from global is lambda nonlocal pass raise \
    with yield self";

/// A name as every language can take it.
pub(super) fn ident(name: &str) -> String {
    if RESERVED.split_whitespace().any(|w| w == name) {
        format!("{name}_")
    } else {
        name.to_string()
    }
}

/// The name of a node with its package and parents, joined by underscores.
pub(super) fn qualified(node: &str) -> String {
    ident(&node.replace('.', "_"))
}

/// The names used at the top of the file, with the node each stands for.
#[derive(Default)]
pub(super) struct Names(BTreeMap<String, String>);

impl Names {
    /// Takes a name for a node, or says which node has it.
    pub(super) fn take(&mut self, name: &str, node: &str) -> Result<(), String> {
        match self.0.insert(name.to_string(), node.to_string()) {
            Some(first) if first != node => Err(format!(
                "erpc: {first} and {node} are both named {name} in eRPC, which has one space of names; rename one"
            )),
            _ => Ok(()),
        }
    }
}

/// The names of the members of one struct, which no list of its proto has all of:
/// `has_x` is there for an optional `x`.
#[derive(Default)]
pub(super) struct Members(Vec<String>);

impl Members {
    /// The members whose names the proto gives, taken before any other.
    pub(super) fn with(names: impl Iterator<Item = String>) -> Members {
        Members(names.collect())
    }

    /// A free name for a member the proto does not have.
    pub(super) fn free(&mut self, wanted: &str) -> String {
        let mut name = ident(wanted);
        while self.0.contains(&name) {
            name.push('_');
        }
        self.0.push(name.clone());
        name
    }
}
