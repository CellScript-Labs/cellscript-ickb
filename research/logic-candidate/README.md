# Independent Logic compiler candidate

This [recorded pair](signed-logic.json) repeats the [signed Data1 experiment](../../docs/SIGNED_LOGIC.md) on two fresh chains. The runner uses the pinned release toolchain and a separately compiled development ELF. The [source](../../src/logic.cell) SHA-256 was `8a1bcb593458a21caf38bc4ed84a946da8c008069100e42692350e6b31eefe1a`. The compiler study used [this candidate revision](../function-frames/candidate.rev) with the same `verify` Action entry, `riscv64-elf` target, `ckb` profile, default optimizations and `DenyFailClosed` policy. The development revision or an independently retained ELF is required to reproduce this comparison.

From the repository root, set `CKB_BIN` to a local executable built at [the node pin](../../node/ckb.rev), then supply the candidate ELF.

```bash
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./research/logic-candidate/replay.sh /path/to/ickb-logic.elf
```

The [script](replay.sh) accepts only SHA-256 `a3378f25971e0010cdc3e0bd51a203d3461ec9841cf7a80e5bee5e9cbc160cc6`. It copies the runner to a temporary directory, changes its expected digest and executable name, then verifies the archived and new signed transactions separately. No development compiler dependency or ELF enters the ordinary build.

| Recorded Logic group | ELF bytes | Deposit cycles | Receipt conversion cycles |
| --- | ---: | ---: | ---: |
| Original in this experiment | 54,656 | 85,518 | 75,905 |
| [Public compiler in the earlier trial](../../docs/signed-logic.json) | 31,600 | 51,429 | 54,283 |
| Development compiler in this experiment | 31,528 | 51,393 | 54,247 |

All eight transactions committed and all sixteen invalid controls failed in dry-run. Both deposits used height 53 and both conversions yielded 97,390,488,752 units. Each Logic group used 36 fewer cycles than in the earlier public compiler trial. Deployment identities, outpoints and signatures differ. The experiment measures these specific signed examples with their actual deployments. It does not isolate the compiler as the only cause of a cycle change.

The candidate changes the Logic Script hash to `59ef1cd4efa243d738786dd31cfd366c70a89d4a34627b1fc6a625e93395fb7c`. In the crossed-identity control, the candidate receipt aimed at the original token now fails in the input Logic Type with 11. The reverse direction fails in the output xUDT Type with −52. Both Types have grounds to reject. The [pinned node's group ordering](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L657-L659) makes the first observable failure depend on the new hashes.
