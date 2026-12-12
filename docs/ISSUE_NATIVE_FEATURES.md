# Issue candidate · Native library fails to compile with only vm-runner enabled

**Status** Draft, unfiled. **Severity** High for downstream Rust integration.
Observed on Linux x86-64 with Rust 1.97.1, compiler 1f465296582894c0269e890a6fd05c8f9fc1e1b8,
package 0.33.0-alpha.2, Edition 2027 authoring v14.

From this repository, run the following isolated consumer test.

```bash
set -eu
./scripts/prepare.sh
consumer=$(mktemp -d)
mkdir "$consumer/src"
echo 'fn main() {}' > "$consumer/src/main.rs"
cat > "$consumer/Cargo.toml" <<TOML
[package]
name = "native-consumer"
version = "0.0.0"
edition = "2024"

[dependencies]
cellscript = { path = "$PWD/.deps/cellscript", default-features = false, features = ["vm-runner"] }
TOML
cp Cargo.lock "$consumer/Cargo.lock"
cargo check --manifest-path "$consumer/Cargo.toml"
```

Expected a usable native library or a single documented unsupported-feature
diagnostic. The original iCKB harness build produced 246 errors including
unresolved imports of clap, base64 and colored. The REPL, package and bundle
paths reach optional CLI functionality. Enabling `cli` alongside `vm-runner`
builds the harness. This costs a library consumer the CLI dependency closure.

Please test the native no-default-feature matrix in a separate consumer.
Gate optional CLI-only modules and imports consistently or explicitly
document and enforce supported native feature sets. Keep the browser
compilation path and its size limit independent. Re-run this reproducer and
the ten downstream fixtures against each candidate. No protocol-specific
language addition is needed.

## Resolution check · 2026-12-12

Local change `af72b53ec` passed the independent native consumer test and five library feature configurations. The new development gate checks VM-only compilation separately to prevent workspace feature unification from hiding CLI imports. The research repositories retain their original compiler pin. Keep this candidate unfiled while the development fix awaits publication.
