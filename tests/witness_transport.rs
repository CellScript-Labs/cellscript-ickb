//! Public CI checks the archived carrier and witness declarations. See research/witness-transport for live admission.
// SPDX-License-Identifier: MIT
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;

const LAB: &str = "research/witness-transport";
fn read(name: &str) -> Value {
    serde_json::from_slice(&fs::read(format!("{LAB}/{name}.json")).unwrap()).unwrap()
}

#[test]
fn dual_admission_binds_the_same_signed_fill_and_the_archived_slot_inventory() {
    let signed = read("signed-modes");
    let node: Value = serde_json::from_str(include_str!("../research/failure-abi/signed.json")).unwrap();
    let arm = &node["cellscript"];
    assert_eq!(signed["developer"], "compiled-source");
    assert_eq!(signed["architect"], "independent");
    assert_eq!(signed["raw_transaction_hash"], arm["filled"]["tx_hash"]);
    assert_eq!(signed["tx_sha256"], arm["admission"]["sha256"]);
    assert_eq!(signed["tx_bytes"], 788);
    assert_eq!(signed["cycles"], 100559);
    assert_eq!(arm["filled"]["cycles"], format!("0x{:x}", signed["cycles"].as_u64().unwrap()));
    assert_eq!(arm["filled"]["status"]["status"], "committed");
    let recipe = read("signed-recipe");
    for (i, id) in ["limit", "order"].into_iter().enumerate() {
        assert_eq!(recipe["actions"][id]["entry"]["script"], arm["posted"]["tx"]["outputs"][i]["lock"]);
    }
    let facts = read("transport");
    let vectors = read("inputs");
    let actual = facts["results"].as_array().unwrap();
    assert_eq!(actual.len(), 127);
    let declared = vectors.as_array().unwrap();
    assert_eq!(declared.len(), actual.len());
    let mut counts = [0; 5];
    for (row, vector) in actual.iter().zip(declared) {
        assert_eq!(row["original_hash"], vector["tx_hash"]);
        assert_eq!(row["source"], vector["source"]);
        assert_eq!(row["project"], vector["slug"]);
        let slots = vector["slots"].as_array().unwrap();
        assert_eq!(row["slots"], slots.len());
        let mut raw = vec![];
        let mut sealed = vec![];
        for (i, s) in slots.iter().enumerate() {
            if s["field"] != "WitnessArgs" {
                raw.push(i);
            }
            if s["field"] == "empty" {
                assert_eq!(s["value"], "0x");
                counts[3] += 1;
            }
            if !s["seal"].is_null() {
                assert!(raw.contains(&i));
                let start = s["seal"]["start"].as_u64().unwrap();
                let len = s["seal"]["length"].as_u64().unwrap();
                let bytes = hex::decode(s["value"].as_str().unwrap().strip_prefix("0x").unwrap()).unwrap();
                assert!(len > 0 && start.checked_add(len).unwrap() <= bytes.len() as u64);
                sealed.push(i);
            }
            if s["value"].is_null() {
                assert_eq!(row["project"], "rgbpp");
                assert_eq!(i, 1);
                assert!(s["fixture"].is_string() && s["unlock_sha256"].is_string());
                counts[4] += 1;
            }
        }
        assert_eq!(row["raw"], serde_json::json!(raw));
        assert_eq!(row["sealed"], serde_json::json!(sealed));
        assert_eq!(row["rejected_edits"], raw.len());
        counts[0] += slots.len();
        counts[1] += raw.len();
        counts[2] += sealed.len();
    }
    assert_eq!(counts, [318, 226, 100, 50, 4]);
    for line in include_str!("../research/witness-transport/SHA256SUMS").lines() {
        let (digest, file) = line.split_once("  ").unwrap();
        let content = fs::read(format!("{LAB}/{file}")).unwrap();
        assert_eq!(hex::encode(Sha256::digest(content)), digest, "{file}");
    }
}
