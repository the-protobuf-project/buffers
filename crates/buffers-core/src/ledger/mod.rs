//! The ordinal ledger: slot derivation, precedence, the lock file.
//!
//! Port of protokit's `ordinal.go`, `ordinal_assign.go`, `ordinal_enum.go`,
//! the slot parts of `slots.go`, `lock.go` and `lock_record.go`. A slot is a
//! wire-format promise: nothing here may come out different from the Go code.
//! Precedence is derived, then the ledger, then an explicit pin; every
//! disagreement is a diagnostic.

mod assign;
mod derive;
mod drive;
mod emit;
mod enums;
mod gosort;
mod header;
mod lock;
mod lock_index;
mod merge;
mod methods;
mod read;
mod read_err;
mod read_num;
mod read_raw;
mod record;
mod store;
mod types;

pub use assign::{assign_field_ordinals, or_default, report_unreserved_gaps};
pub use derive::{Derived, MAX_ORDINAL_SPACE, derive_ordinals};
pub use drive::{Assigned, ListResult, MessageResult, assign_slots};
pub use enums::{assign_enum_ordinals, join_numbers};
pub use gosort::sort_slice;
pub use header::LOCK_HEADER;
pub use lock::{
    EnumSlots, LOCK_FILE_NAME, LOCK_VERSION, Lock, MessageSlots, MethodEntry, ServiceSlots,
    SlotEntry,
};
pub use merge::keep_unseen;
pub use methods::assign_method_ordinals;
pub use read::{load_lock, parse_lock};
pub use record::Recorder;
pub use store::{Guard, WriteError, guard, replace};
pub use types::{
    Assignment, EnumInput, MessageInput, MethodInput, OrdinalSource, ReservedRange, ServiceInput,
    Slot, SlotInput,
};
