# Sources and licenses

The implementation, contracts, proofs and test programs here use GPL-3.0-only.

- The [Postcard wire format](https://github.com/jamesmunns/postcard/blob/f02e1047fb7fcab023000aa63ffca06fea44836e/spec/src/wire-format.md)
  describes the encoding. This repository implements a subset independently.
- [postcard 1.2.0](https://crates.io/crates/postcard/1.2.0) supplies the Rust reference for tests and timings.
  Cargo fetches it for those drivers. It is distributed under
  [MIT](licenses/postcard/LICENSE-MIT) or [Apache-2.0](licenses/postcard/LICENSE-APACHE).
  The crate archive SHA-256 is `5431b3dcfdf6d1985c87d11f267a171c0dec0a8cd544c6727b747d36365f1fca`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies with licenses in their repository.
