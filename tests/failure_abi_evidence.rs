//! Archived observations. The executable differential is in research/failure-abi/replay.sh.
// SPDX-License-Identifier: MIT
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;

const LAB: &str = "research/failure-abi";

fn load(path: &str) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn digest(path: &str) -> String {
    hex::encode(Sha256::digest(fs::read(path).unwrap()))
}

fn rows(data: &Value) -> &[Value] {
    data.get("pairs").unwrap_or(data).as_array().unwrap()
}

fn code(row: &Value) -> i64 {
    let n = row["exit"].as_i64().unwrap();
    assert!((-128..=127).contains(&n));
    n
}

fn identity(row: &Value) -> &Value {
    row.get("elf_sha256").unwrap_or(&row["generations"][0]["sha256"])
}

#[test]
fn bind_upstream_programs_ordered_inputs_and_exits() {
    let report = load(&format!("{LAB}/report.json"));
    assert_eq!(report["compiler"], include_str!("../research/failure-abi/compiler.rev").trim());
    assert_eq!(report["baseline"], include_str!("../research/failure-abi/baseline.rev").trim());
    assert_eq!(report["upstream"], include_str!("../upstream.rev").trim());
    assert_eq!(report["equivalence_proven"], false);
    let mut counts = (0, 0, 0);
    for sample in report["samples"].as_array().unwrap() {
        let name = sample["name"].as_str().unwrap();
        let control = format!("{LAB}/control/{name}.json");
        let mapped = format!("{LAB}/candidate/{name}.json");
        assert_eq!(sample["unannotated_replay_sha256"], digest(&control));
        assert_eq!(sample["candidate_replay_sha256"], digest(&mapped));
        let data = [load(&format!("docs/{name}.json")), load(&control), load(&mapped)];
        let [old, before, after] = data.each_ref().map(rows);
        assert_eq!((old.len(), before.len()), (after.len(), after.len()));
        assert_eq!(sample["pairs"], after.len());
        let mut changed = 0;
        let mut rejects = 0;
        for ((h, a), b) in old.iter().zip(before).zip(after) {
            let upstream = code(&h["upstream"]);
            let previous = code(&a["cellscript"]);
            assert_eq!(upstream, code(&h["cellscript"]));
            assert_eq!(previous == 0, upstream == 0);
            assert_eq!(code(&b["cellscript"]), upstream, "{name}");
            assert_eq!(identity(&b["cellscript"]), &sample["mapped"]["elf_sha256"]);
            assert_eq!(identity(&a["cellscript"]), &sample["control"]["elf_sha256"]);
            assert_eq!(a["cellscript"]["tx_bytes"], b["cellscript"]["tx_bytes"]);
            assert!(b["cellscript"]["group_cycles"].as_u64().unwrap() > 0);
            assert_eq!(a["cellscript"]["witnesses_sha256"], b["cellscript"]["witnesses_sha256"]);
            let stable = |mut row: Value| {
                row.as_object_mut().unwrap().remove("cellscript").unwrap();
                if let Some(claim) = row.get_mut("claim_type").and_then(Value::as_object_mut) {
                    let result = claim.remove("cellscript").unwrap();
                    assert_eq!(code(&result), code(&claim["upstream"]));
                }
                row
            };
            assert_eq!(stable(h.clone()), stable(a.clone()));
            assert_eq!(stable(a.clone()), stable(b.clone()));
            changed += usize::from(previous != upstream);
            rejects += usize::from(upstream != 0);
        }
        assert_eq!(sample["before_exit_differences"], changed);
        assert_eq!(sample["after_exit_differences"], 0);
        assert_eq!(sample["rejected"], rejects);
        counts.0 += after.len();
        counts.1 += rejects;
        counts.2 += changed;
        if let Some(extra) = data[1].get("missing_delegate") {
            assert_ne!(code(extra), 0);
            assert_eq!(code(extra), code(&data[2]["missing_delegate"]));
        }
    }
    assert_eq!(counts, (79, 52, 20));
    let wide = load(&format!("{LAB}/candidate/wide.json"));
    assert_eq!(rows(&wide).len(), 14);
    for row in rows(&wide) {
        assert_eq!(code(&row["cellscript"]), code(&row["upstream"]));
    }
    let replacements = load(&format!("{LAB}/candidate/replacements.json"));
    assert_eq!(rows(&replacements).len(), 4);
    for row in rows(&replacements) {
        let exits =
            rows(&row["cases"]).iter().map(|case| rows(&case["groups"]).iter().map(code).collect::<Vec<_>>()).collect::<Vec<_>>();
        assert_eq!(exits, [[0, 0, 0], [18, 0, 0], [0, 12, 0], [0, 0, -52]]);
    }
}

fn failures(value: &Value, out: &mut Vec<(String, String, i64)>) {
    if let Some(found) = value.get("matched_expected") {
        assert_eq!(found, true);
        let expected = &value["expected"];
        let exit = expected["error_code"].as_i64().unwrap();
        assert_ne!(exit, 0);
        out.push((value["label"].as_str().unwrap().into(), expected["source"].as_str().unwrap().into(), exit));
    } else if let Some(fields) = value.as_object() {
        for v in fields.values() {
            failures(v, out);
        }
    } else if let Some(items) = value.as_array() {
        for v in items {
            failures(v, out);
        }
    }
}

#[test]
fn signed_rejections_preserve_the_script_group_and_exit() {
    let mut pairs = 0;
    let additional = 0;
    let mut receipts = Vec::new();
    for file in ["signed.json"] {
        let evidence = load(&format!("{LAB}/{file}"));
        assert_eq!(evidence["revision"], include_str!("../node/ckb.rev").trim());
        assert_eq!(evidence["binary_sha256"], "0x1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b");
        let trials = evidence.get("trials").map(|v| v.as_array().unwrap().as_slice()).unwrap_or(std::slice::from_ref(&evidence));
        for trial in trials {
            let mut original = vec![];
            let mut candidate = vec![];
            failures(&trial["original"], &mut original);
            failures(&trial["cellscript"], &mut candidate);

            original.sort();
            candidate.sort();
            assert_eq!(original, candidate);
            pairs += original.len();
        }
        receipts.push(evidence);
    }
    assert_eq!((pairs, additional), (6, 0));
    let evidence = serde_json::to_string(&receipts).unwrap();
    let report = load(&format!("{LAB}/report.json"));
    for sample in report["samples"].as_array().unwrap() {
        if sample["entry"] == "pair" {
            continue;
        }
        assert!(evidence.contains(sample["mapped"]["elf_sha256"].as_str().unwrap()));
    }
}

#[test]
fn check_archived_file_digests_and_selected_sources() {
    let manifest = fs::read_to_string(format!("{LAB}/SHA256SUMS")).unwrap();
    assert!(manifest.lines().count() >= 10);
    for line in manifest.lines() {
        let (expected, file) = line.split_once("  ").unwrap();
        assert_eq!(digest(&format!("{LAB}/{file}")), expected, "{file}");
    }
    let report = load(&format!("{LAB}/report.json"));
    for entry in report["entries"].as_object().unwrap().values() {
        let source = entry["source"].as_str().unwrap();
        assert_eq!(entry["control_source"]["sha256"], digest(&format!("{LAB}/baseline/{source}")));
        assert_eq!(entry["checker_accepted"], true);
        assert_eq!(entry["strict_issues"], 0);
        if !entry["failure_abi"].is_null() {
            assert_eq!(entry["mapped_source"]["sha256"], digest(&format!("{LAB}/source/{source}")));
            assert!(entry["mapped_failure_proofs"].as_u64().unwrap() > 0);
        }
    }
}
