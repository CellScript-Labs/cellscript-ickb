# Original iCKB Logic tests

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/LOGIC_LEGACY.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

The [original tests](https://github.com/ickb/contracts/blob/f7bbf7fe691d449a68a4b973d3102b7af28b2c9b/scripts/tests/src/tests.rs) run unchanged on all three Logic binaries. This is an additional host test suite at the original pin. The [current test inventory](LOGIC.md) uses a newer test harness against the same reference binary.

Start with the evidence directory printed by `./scripts/logic-upstream.sh`. Replace the example directory name below with that path. The [legacy runner](../scripts/logic-legacy.sh) extracts the old scripts directory using Git and tar into a new location under `target/`. It confirms the reference ELF is byte-identical to the original release, verifies all three Logic digests, builds the two original tests under Rust 1.74.0 with the original lockfile and runs them serially against each previously staged binary. The original dependencies include ckb-testtool 0.11.0 and ckb-vm 0.24.8.

```bash
rustup toolchain install 1.74.0 --profile minimal
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/logic-legacy.sh target/logic.XXXXXXXX
```

| Original test | Expected by test | Reference | Default | Inlining disabled |
| --- | --- | ---: | ---: | ---: |
| `test_empty_args` | Exit 5 | 6 | 6 | 6 |
| `test_success` | Success | 5 | 5 | 5 |

Each legacy suite finishes with zero passes, two failures, zero ignored tests and test process exit 101. The runner succeeds only after reproducing these known failures. The first test leaves args empty but spends a Logic-locked Cell without the required DAO deposit. The second supplies a single argument byte `42` to a script requiring empty args. Both reject on input 0's Lock. Deployment Type hashes in these historical tests vary with each local deployment. The comparison records the role and actual exits. These two contradictory assertions remain outside the 268 newer tests.
