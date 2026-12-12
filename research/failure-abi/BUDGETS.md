# Cost targets

The initial three pilots set these targets before this extension. See [the measurements](README.md) for each result.

- Hold the source fixed and compare the two development compilers. Require identical ELF bytes, verdicts, exits, group cycles and guest memory observations.
- Change only the protocol implementation on the new compiler. Target no increase in successful cycles, peak stack or ELF size. Report increases independently. Keep every required authorization check.
- Treat a constant terminal error and a complete compatibility rewrite as different experiments. New size checks, arithmetic, helper calls and changed signing messages can affect the latter.
- Count only the original corpus in the main comparison. Keep signed node checks, mixed deployments and additional boundary probes separate.
