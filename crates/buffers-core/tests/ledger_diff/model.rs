//! The case and result files the Go program reads and writes.

use serde::Deserialize;
use std::collections::BTreeMap;

/// One slot of the case file.
#[derive(Deserialize)]
pub struct JSlot {
    pub node: String,
    pub name: String,
    pub number: i32,
    pub pin: i32,
    #[serde(rename = "hasPin")]
    pub has_pin: bool,
}

/// One message of the case file.
#[derive(Deserialize)]
pub struct JMsg {
    pub node: String,
    pub fields: Vec<JSlot>,
    pub reserved: Vec<[i32; 2]>,
}

/// One enum of the case file.
#[derive(Deserialize)]
pub struct JEnum {
    pub node: String,
    pub values: Vec<JSlot>,
}

/// One method of the case file.
#[derive(Deserialize)]
pub struct JMethod {
    pub node: String,
    pub name: String,
    pub pin: i32,
}

/// One service of the case file.
#[derive(Deserialize)]
pub struct JSvc {
    pub node: String,
    pub methods: Vec<JMethod>,
}

/// One old ledger entry.
#[derive(Deserialize)]
pub struct JOldE {
    pub number: i32,
    pub ordinal: i32,
    pub name: String,
}

/// One old method entry.
#[derive(Deserialize)]
pub struct JOldM {
    pub name: String,
    pub ordinal: i32,
}

/// The prior ledger of a case.
#[derive(Deserialize)]
pub struct JOld {
    pub messages: BTreeMap<String, Vec<JOldE>>,
    pub enums: BTreeMap<String, Vec<JOldE>>,
    pub services: BTreeMap<String, Vec<JOldM>>,
}

/// One case.
#[derive(Deserialize)]
pub struct JCase {
    pub old: JOld,
    pub messages: Vec<JMsg>,
    pub enums: Vec<JEnum>,
    pub services: Vec<JSvc>,
    pub pin: String,
}

/// One diagnostic of the result file.
#[derive(Deserialize, PartialEq, Debug)]
pub struct JDiag {
    pub rule: String,
    pub node: String,
    pub message: String,
    pub hint: String,
}

/// One assignment of the result file.
#[derive(Deserialize, PartialEq, Debug, Clone)]
pub struct JAsg {
    pub node: String,
    pub ordinal: i32,
    pub source: String,
}

/// One result.
#[derive(Deserialize)]
pub struct JRes {
    pub yaml: String,
    pub diags: Vec<JDiag>,
    pub sorted: Vec<JDiag>,
    pub msgs: Option<Vec<Vec<JAsg>>>,
    pub reserved: Option<Vec<Option<Vec<[i32; 2]>>>>,
    pub enums: Option<Vec<Vec<JAsg>>>,
    pub svcs: Option<Vec<Option<Vec<JAsg>>>>,
}
