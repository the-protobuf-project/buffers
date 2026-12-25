//! Differential check against the Go tool.
//!
//! `BUFFERS_DIFF_DIR` names a directory with `cases.json` (random inputs) and
//! `results.json` (what protokit's Go code made of them). The test is ignored by
//! default, so a plain run never reads it as passed; run it with
//! `BUFFERS_DIFF_DIR=DIR cargo test --test ledger_diff -- --ignored`. A missing
//! variable or file fails it. It compares the ledger bytes, every diagnostic in report order
//! and in sorted order, and every assignment, and prints the count of mismatches.

mod convert;
mod model;

use buffers_core::diag::sort_diags;
use buffers_core::ledger::{
    EnumInput, MessageInput, MethodInput, ReservedRange, ServiceInput, assign_slots,
};
use convert::{ja, jd, old_lock, slots};
use model::{JCase, JRes};

/// Runs one case and says what differed from Go.
fn check(c: &JCase, want: &JRes) -> Vec<&'static str> {
    let messages: Vec<MessageInput> = c
        .messages
        .iter()
        .map(|m| MessageInput {
            full_name: m.node.clone(),
            fields: slots(&m.fields),
            reserved: m
                .reserved
                .iter()
                .map(|r| ReservedRange {
                    start: r[0],
                    end: r[1],
                })
                .collect(),
        })
        .collect();
    let enums: Vec<EnumInput> = c
        .enums
        .iter()
        .map(|e| EnumInput {
            full_name: e.node.clone(),
            values: slots(&e.values),
        })
        .collect();
    let services: Vec<ServiceInput> = c
        .services
        .iter()
        .map(|s| ServiceInput {
            full_name: s.node.clone(),
            methods: s
                .methods
                .iter()
                .map(|m| MethodInput {
                    node: m.node.clone(),
                    name: m.name.clone(),
                    pin: m.pin,
                })
                .collect(),
        })
        .collect();
    let mut diags = Vec::new();
    let got = assign_slots(
        &old_lock(&c.old),
        &messages,
        &enums,
        &services,
        &c.pin,
        &mut |d| diags.push(d),
    );
    let mut bad = Vec::new();
    if got.lock.marshal() != want.yaml {
        bad.push("yaml");
    }
    if jd(&diags) != want.diags {
        bad.push("diags");
    }
    sort_diags(&mut diags);
    if jd(&diags) != want.sorted {
        bad.push("sorted");
    }
    let wm = want.msgs.clone().unwrap_or_default();
    if got.messages.len() != wm.len()
        || got
            .messages
            .iter()
            .zip(&wm)
            .any(|(g, w)| ja(&g.assignments) != *w)
    {
        bad.push("messages");
    }
    let wr = want.reserved.clone().unwrap_or_default();
    let reserved: Vec<Vec<[i32; 2]>> = got
        .messages
        .iter()
        .map(|m| m.reserved.iter().map(|s| [s.ordinal, s.number]).collect())
        .collect();
    if reserved
        .iter()
        .zip(&wr)
        .any(|(g, w)| g != w.as_deref().unwrap_or_default())
    {
        bad.push("reserved");
    }
    let we = want.enums.clone().unwrap_or_default();
    if got.enums.len() != we.len()
        || got
            .enums
            .iter()
            .zip(&we)
            .any(|(g, w)| ja(&g.assignments) != *w)
    {
        bad.push("enums");
    }
    let ws = want.svcs.clone().unwrap_or_default();
    if got.services.len() != ws.len()
        || got
            .services
            .iter()
            .zip(&ws)
            .any(|(g, w)| ja(&g.assignments) != *w.as_deref().unwrap_or_default())
    {
        bad.push("services");
    }
    bad
}

#[test]
#[ignore = "one-time comparison with the Go code: set BUFFERS_DIFF_DIR and run with --ignored"]
fn rust_matches_go_on_random_cases() {
    let dir = std::env::var("BUFFERS_DIFF_DIR")
        .expect("BUFFERS_DIFF_DIR must name a directory with cases.json and results.json");
    let read = |name: &str| {
        std::fs::read(format!("{dir}/{name}"))
            .unwrap_or_else(|e| panic!("cannot read {dir}/{name}: {e}"))
    };
    let cases: Vec<JCase> = serde_json::from_slice(&read("cases.json")).expect("cases.json");
    let results: Vec<JRes> = serde_json::from_slice(&read("results.json")).expect("results.json");
    assert_eq!(cases.len(), results.len());
    let mut mismatches = 0;
    for (i, (c, r)) in cases.iter().zip(&results).enumerate() {
        let bad = check(c, r);
        if !bad.is_empty() {
            mismatches += 1;
            eprintln!("case {i}: differs in {bad:?}");
        }
    }
    eprintln!("cases: {}, mismatches: {mismatches}", cases.len());
    assert_eq!(mismatches, 0);
}
