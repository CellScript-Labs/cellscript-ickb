// SPDX-License-Identifier: MIT
//! Serialization only. These witnesses belong to different signed transactions.
//! The carrier supplies two independently checked artifacts for the packing API.
use cellscript::protocol_bundle::{ProtocolBundleInput, ProtocolBundleVerifier};
use cellscript::{
    package::frozen_interface::{EntrySelection, compile_ordinary_module},
    protocol_bundle::check_compiled_protocol_bundle,
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_testtool::ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::{fs, path::Path};
fn encode(b: &[u8]) -> String {
    format!("0x{}", hex::encode(b))
}
fn hash(b: &[u8]) -> String {
    encode(&cellscript::ckb_blake2b256(b))
}
fn args(bytes: &[u8]) -> Value {
    let parsed = packed::WitnessArgs::from_slice(bytes).unwrap();
    let mut out = json!({});
    for (name, f) in [("lock", parsed.lock()), ("input_type", parsed.input_type()), ("output_type", parsed.output_type())] {
        if let Some(f) = f.to_opt() {
            let bytes = f.raw_data();
            out[name] = json!(hash(&bytes));
            out[format!("{name}_bytes")] = json!(encode(&bytes));
        }
    }
    out
}
#[test]
fn preserve_frozen_vectors() {
    let carrier = std::env::var("CARRIER").unwrap();
    let base = Path::new(&carrier);
    let template: Value = serde_json::from_slice(&fs::read(base.join("architect.json")).unwrap()).unwrap();
    let vectors: Vec<Value> = serde_json::from_slice(&fs::read("vectors.json").unwrap()).unwrap();
    let mut verifier = ProtocolBundleVerifier::default();
    let developer: Value = serde_json::from_slice(&fs::read(base.join("developer.json")).unwrap()).unwrap();
    let pinned = ["limit", "order"].map(|id| {
        let path = base.join(id).canonicalize().unwrap();
        let source = camino::Utf8Path::from_path(&path).unwrap();
        let module = compile_ordinary_module(source, "dev", Default::default(), EntrySelection::Lock("unlock".into())).unwrap();
        (id.to_owned(), module)
    });
    let modules = pinned.iter().map(|(id, m)| (id.clone(), m)).collect::<BTreeMap<_, _>>();
    let mut results = vec![];
    let mut totals = [0usize; 6];
    for fixture in vectors {
        let mut data = template.clone();
        let mut claims = vec![];
        let mut slots = vec![];
        let mut original = vec![];
        let mut raw = vec![];
        let mut sealed = vec![];
        let slug = fixture["slug"].as_str().unwrap();
        for (i, slot) in fixture["slots"].as_array().unwrap().iter().enumerate() {
            let bytes = hex::decode(slot["value"].as_str().unwrap().strip_prefix("0x").unwrap()).unwrap();
            if slot["field"] == "WitnessArgs" {
                slots.push(args(&bytes));
            } else {
                let schema = hash(format!("transport/{slug}/{}/{i}/{}", fixture["source"], slot["field"]).as_bytes());
                let commitment = hash(&bytes);
                let domain = format!("frozen-vector-{slug}");
                slots.push(json!({"raw":{"schema_hash":schema,"bytes":encode(&bytes),"commitment":commitment}}));
                for (artifact, ownership) in [("limit", "exclusive-write"), ("order", "shared-read")] {
                    claims.push(json!({"name":format!("slot-{i}"),"index":i,"artifact":artifact,"field":"raw",
             "abi":schema,"ownership":ownership,"value_commitment":commitment,"signing_domain":domain}));
                }
                raw.push(i);
                if !slot["seal"].is_null() {
                    sealed.push(i);
                }
            }
            original.push(bytes);
        }
        data["transaction"]["witnesses"] = json!(slots);
        data["witnesses"] = json!(claims);
        let input: ProtocolBundleInput = serde_json::from_value(data.clone()).unwrap();
        let report = verifier.check(&input, base).unwrap_or_else(|e| panic!("{slug}: {e}"));
        assert_eq!(report.status, "ok", "{} {:?}", slug, report.conflicts);
        let (packed, _) = materialize_protocol_bundle_report(&serde_json::to_vec(&report).unwrap()).unwrap();
        let mut dev = developer.clone();
        dev["transaction"]["witnesses"] = json!(slots);
        dev["witnesses"] = json!(claims);
        let compiled = check_compiled_protocol_bundle(&serde_json::from_value(dev).unwrap(), base, &modules).unwrap();
        assert_eq!(compiled.status, "ok");
        assert_ne!(compiled.bundle_hash, report.bundle_hash);
        let (ordinary, _) =
            materialize_compiled_protocol_bundle_report(&serde_json::to_vec(&compiled).unwrap(), &compiled.bundle_hash).unwrap();
        assert_eq!(ordinary.data().as_slice(), packed.data().as_slice());
        let witnesses = packed.data().witnesses();
        assert_eq!(witnesses.len(), original.len());
        for (i, b) in original.iter().enumerate() {
            assert_eq!(&witnesses.get(i).unwrap().raw_data()[..], b);
        }
        let mut refused = 0;
        for &i in &raw {
            let mut changed = data.clone();
            let mut b = original[i].clone();
            if b.is_empty() {
                b.push(1)
            } else {
                let pos = fixture["slots"][i]["seal"]["start"].as_u64().unwrap_or(0) as usize;
                b[pos] ^= 1;
            }
            changed["transaction"]["witnesses"][i]["raw"]["bytes"] = json!(encode(&b));
            let bad: ProtocolBundleInput = serde_json::from_value(changed).unwrap();
            let error = verifier.check(&bad, base).unwrap_err().to_string();
            assert!(error.contains("commitment"), "{error}");
            let mut invalid: ProtocolBundleInput = serde_json::from_value(developer.clone()).unwrap();
            invalid.transaction.witnesses = bad.transaction.witnesses;
            invalid.witnesses = bad.witnesses;
            let err = check_compiled_protocol_bundle(&invalid, base, &modules).unwrap_err().to_string();
            assert!(err.contains("commitment"), "{err}");
            refused += 1;
        }
        totals[0] += 1;
        totals[1] += original.len();
        totals[2] += raw.len();
        totals[3] += sealed.len();
        totals[4] += refused;
        totals[5] += original.iter().filter(|x| x.is_empty()).count();
        results.push(json!({"project":slug,"source":fixture["source"],"original_hash":fixture["tx_hash"],"slots":original.len(),
         "packed_vector_hash":hash(witnesses.as_slice()), "raw":raw,"sealed":sealed,"rejected_edits":refused}));
    }
    assert_eq!(totals, [127, 318, 226, 100, 226, 50]);
    let output = json!({"transactions":totals[0],"slots":totals[1],"frozen_raw":totals[2],"already_sealed":totals[3],
    "rejected_edits":totals[4],"empty":totals[5],"modes":["compiled-source","independent"],"execution":"serialization-only","results":results});
    fs::write("target/transport.json", serde_json::to_string_pretty(&output).unwrap() + "\n").unwrap();
}
