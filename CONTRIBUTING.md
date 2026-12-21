# Contributing

Use the [private channel](SECURITY.md) for security reports. For other changes, include a small synthetic example,
the expected field type and the exact bytes that should remain.

1. Link the relevant [wire format rule](https://github.com/jamesmunns/postcard/blob/f02e1047fb7fcab023000aa63ffca06fea44836e/spec/src/wire-format.md)
   and point to its definition in [the model](postcard/specs/Lib.antt).
2. Preserve public contracts and round-trip laws. Add an accepted input, a truncated input and a suffix test.
3. Run the [quickstart](README.md#quickstart) on x86-64 Linux and provide the build exit and comparison count.
   For performance changes, run both timing programs on the same machine.
4. Record third-party material in [THIRD_PARTY.md](THIRD_PARTY.md). Contribute under GPL-3.0-only.
