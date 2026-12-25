//! The plain input and result types of the ordinal pass.
//!
//! They are the ledger's own, so it does not depend on the message graph: the
//! graph's builder copies what it knows into these.

/// Where an assigned ordinal came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrdinalSource {
    /// Computed from the proto field number; the only source on a first run.
    Derived,
    /// Read from buffers.lock.
    Locked,
    /// Declared by the vocabulary's ordinal option.
    Pinned,
}

impl OrdinalSource {
    /// The word a diagnostic uses: `derived`, `ledger` or `pinned`.
    pub fn name(self) -> &'static str {
        match self {
            OrdinalSource::Locked => "ledger",
            OrdinalSource::Pinned => "pinned",
            OrdinalSource::Derived => "derived",
        }
    }
}

/// One inclusive `reserved N to M;` span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReservedRange {
    /// First reserved number.
    pub start: i32,
    /// Last reserved number, inclusive.
    pub end: i32,
}

/// One declared field, enum value or method as the assignment sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotInput {
    /// The full name of the field, for diagnostics.
    pub node: String,
    /// The proto name, for the ledger's commentary column.
    pub name: String,
    /// The proto field number or enum value the ordinal is derived from.
    pub number: i32,
    /// An explicitly declared ordinal, meaningful only when `has_pin`.
    pub(super) pin: i32,
    /// Whether `pin` was declared. Only `pinned` sets it, and never for 0.
    pub(super) has_pin: bool,
    /// Whether the field is excluded but still holds its slot.
    pub skip: bool,
}

impl SlotInput {
    /// A slot input with no pin and no skip.
    pub fn new(node: &str, name: &str, number: i32) -> Self {
        Self {
            node: node.to_string(),
            name: name.to_string(),
            number,
            pin: 0,
            has_pin: false,
            skip: false,
        }
    }

    /// The same input pinned to an ordinal. A pin of 0 means "no pin", as in
    /// Go (`slots.go` sets `HasPin` to `Ordinal != 0`), so `pinned(0)` leaves the
    /// input unpinned.
    pub fn pinned(mut self, pin: i32) -> Self {
        self.pin = pin;
        self.has_pin = pin != 0;
        self
    }

    /// The same input excluded from the target but still holding its slot.
    pub fn skipped(mut self) -> Self {
        self.skip = true;
        self
    }

    /// The declared ordinal, if there is one.
    pub fn pin(&self) -> Option<i32> {
        self.has_pin.then_some(self.pin)
    }
}

/// One resolved slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    /// The field or value the slot was assigned to.
    pub node: String,
    /// The resolved slot.
    pub ordinal: i32,
    /// Which of derivation, the ledger or a pin decided it.
    pub source: OrdinalSource,
}

/// A reserved number that holds an ordinal open, which targets emit as a placeholder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// The ordinal the placeholder occupies.
    pub ordinal: i32,
    /// The reserved field number it stands for.
    pub number: i32,
}

/// A message as the ledger sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageInput {
    /// The full proto name.
    pub full_name: String,
    /// Its fields in declaration order.
    pub fields: Vec<SlotInput>,
    /// Its `reserved` ranges, inclusive.
    pub reserved: Vec<ReservedRange>,
}

/// An enum as the ledger sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumInput {
    /// The full proto name.
    pub full_name: String,
    /// Its values in declaration order.
    pub values: Vec<SlotInput>,
}

/// One method of a service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodInput {
    /// The full name of the method, for diagnostics.
    pub node: String,
    /// The method's own name, which is the ledger key.
    pub name: String,
    /// An explicit ordinal; 0 means none, as in Go.
    pub pin: i32,
}

impl MethodInput {
    /// A method with no pin.
    pub fn new(node: &str, name: &str) -> Self {
        Self {
            node: node.to_string(),
            name: name.to_string(),
            pin: 0,
        }
    }

    /// The same method pinned to an ordinal; 0 means no pin, as in Go.
    pub fn pinned(mut self, pin: i32) -> Self {
        self.pin = pin;
        self
    }
}

/// A service as the ledger sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceInput {
    /// The full proto name.
    pub full_name: String,
    /// Its methods in declaration order.
    pub methods: Vec<MethodInput>,
}
