# Maintaining iCKB

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/entry.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

Use the checked header from a committed deposit for the later mint. Reserve each xUDT allocation once, keep the receipt, DAO, owner and order Script groups distinct and handle withdrawal maturity in another transaction.

Use the [signed Logic replay](SIGNED_LOGIC.md) to verify deposit, conversion, transfer and the withdrawal request. Compare it with [the admission ledger](../research/logic-admission/). The Data1 run is outside the native deployment profile. On Data2, the two Type-group steps pass both admission modes. The same ELF under a Lock remains outside the declared Action. Preserve the signature and the empty first witness during a holder withdrawal. For the two-Lock order path, run the [signed node test](SIGNED_NODE.md) on a disposable chain. Confirm the verifier identities, recover both posting signatures and compare the materialized settlement with the committed transaction. Use the [two-mode Recipe replay](ASSURANCE.md#replay-a-committed-settlement) for the separate compiler pin. Keep its receipt, deployment identities and lockfiles together.

## Owned-Owner identity

Keep the [native pair results](PAIR.md) separate from the legacy model. Run `./scripts/pair-upstream.sh` to inspect the preserved failure report. Compare the actual original and translated code hashes before building any new Owner Type or Owned Lock. An existing withdrawal remains bound to the program that created its pair. Require separate live node, signature, maturity and migration review before considering any replacement.

## Replaying signed costs

Keep [both signed transaction sets](SIGNED_NODE.md#two-archived-deployments) separate from the fixed VM matrix. Run `./scripts/compare-settlement.sh` after any dependency change and `./scripts/node.sh` on a fresh local chain. Preserve the exact per-transaction checks and the control that rejects another transaction's cycle count. Retain the review harness lock separately from the public host lock.
