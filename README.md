<p align="center"><img src="docs/logo.svg" width="112" alt="Postcard with a check mark" /></p>
<h1 align="center">postcard-rattle</h1>
<p align="center"><strong>Read one field and keep the next byte exactly where it belongs</strong><br />
A typed subset of <a href="https://docs.rs/postcard/1.2.0/postcard/">postcard 1.2.0</a>
in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/suffix%20recovery-proved-18634b" alt="Suffix recovery proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/Rust%20comparisons-299428-255da3" alt="299,428 comparisons" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

Six bytes can hold a signed number followed by a string. In this [example](example/src/main.rt),
`81 01` is −65 and `03 61 62 63` is the string `abc`. The caller chooses the field types.

```rust
let mut wire = to_allocvec_i64(-65);
wire.extend_from_bytes(b"\x03abc");
assert!(wire.as_slice() == b"\x81\x01\x03abc");
let (n, rest) = take_from_bytes_i64(&wire).unwrap();
let (text, tail) = take_from_bytes_str(rest).unwrap();
assert!(n == -65 && text == "abc" && tail.is_empty());
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact encoding, acceptance, rejection, decoded value and remaining bytes under the model |
| Proved | Recovery of unsigned 64-bit values and byte sequences of 64-bit length with any suffix |
| Proved | The inverse of ZigZag on mathematical integers |
| Tested | 299,428 typed comparisons with Rust postcard 1.2.0 |
| Reviewed by hand | Correspondence between the model and the published Postcard format |

## Features

- Encode unsigned and signed 64-bit integers, byte slices and strings into owned byte vectors.
- Decode byte slices and strings by borrowing their contents from the input.
- Accept redundant integer digits within the format's limits. Emit the shortest representation.
- Check the tenth digit, reject truncated payloads and validate UTF-8 only inside the text field.
- Return the unconsumed suffix after every success. The caller can continue without copying it.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/postcard-rattle.git
cd postcard-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/postcard.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/postcard.bin"
```

Look for build exit 0, `read -65 and abc` and `vector_test: 299428 passed, 0 failed`.

## Formal verification

Appending a second field cannot change how a reader decodes the first field made by the writer.
The [byte sequence law](postcard/specs/Laws.antt) quantifies over every possible suffix, including malformed data.

```mermaid
flowchart LR
    B[Payload] --> E[Prefix the byte count]
    E --> C[Concatenate]
    S[Any suffix] --> C
    C --> D[Decode one byte sequence]
    D --> R[Original payload]
    D --> T[Untouched suffix]
```

### What is proved

- All eight [public functions](postcard/src/lib.rt) have total contracts without caller preconditions.
  Each writer fixes the exact bytes. Each reader relates both success and failure to the [model](postcard/specs/Lib.antt).
- The [laws](postcard/specs/Laws.antt) establish the unsigned and byte sequence round trips,
  including the suffix. Another theorem establishes the inverse of ZigZag for mathematical integers.
- The [example](example/src/main.rt) checks that a caller composing the byte writer and reader gets the input back.

### What the proofs rest on

The model was written from the
[wire format](https://github.com/jamesmunns/postcard/blob/f02e1047fb7fcab023000aa63ffca06fea44836e/spec/src/wire-format.md).
The proofs rely on Rattle's standard library contracts, including UTF-8 validation, and on the checker and runtime
assumptions in [SOUNDNESS.md](SOUNDNESS.md). They do not relate the code directly to the Rust implementation.

### What it took

The library has 73 lines of implementation, 35 of contracts, 39 of model definitions and 36 of proofs.
The count excludes comments, blank lines and the client programs.

## Design

Postcard lengths are counts of bytes on these two payload types. A large count alone never makes the reader
allocate a buffer. It checks the available bytes and splits the slice at the declared offset.

```mermaid
flowchart TD
    I[Input] --> V{Valid length varint?}
    V -- No --> F[Reject]
    V -- Yes --> N{Enough bytes?}
    N -- No --> F
    N -- Yes --> P[Split payload and suffix]
    P --> Q{Text requested?}
    Q -- No --> A[Borrowed field and suffix]
    Q -- Yes --> U{Valid UTF-8 payload?}
    U -- Yes --> A
    U -- No --> F
```

In a 64-bit varint the first nine bytes can carry 63 data bits. If all nine continue, the last byte must be
zero or one. Dropping the next field's first byte by mistake would break the suffix part of the contract.

## API

Each writer returns `Vec<u8>`. Each reader takes `&[u8]` and returns `Option<(T, &[u8])>`. A successful read
leaves the suffix in the second component. All functions live at the root of `postcard`.

| Writer | Reader | Field type T |
|:--|:--|:--|
| `to_allocvec_u64` | `take_from_bytes_u64` | `u64` |
| `to_allocvec_i64` | `take_from_bytes_i64` | `i64` |
| `to_allocvec_bytes` | `take_from_bytes_bytes` | `&[u8]` |
| `to_allocvec_str` | `take_from_bytes_str` | `&str` |

## What is missing

This subset specializes the Rust crate's `to_allocvec` and `take_from_bytes` operations by field type.
It omits generic Serde implementations, derives, other integer widths, floats, structs, enums, maps, streaming,
caller-supplied output buffers, COBS and checksums. Errors collapse to `None`. The target has 64-bit pointers.

## AI skill

The [skill](skills/postcard-rattle/SKILL.md) explains the Bazel target, typed interface and how to use the
suffix law. Review the file before installing it. The [.claude-plugin](.claude-plugin) metadata points to this project.

## Layout

| Directory | Contents |
|:--|:--|
| [postcard/src](postcard/src) | Codec and contracts |
| [postcard/specs](postcard/specs) | Model and recovery laws |
| [postcard/proofs](postcard/proofs) | Termination measures and proof tactics |
| [example](example) | Checked client and sample packet |
| [tests](tests) | Reference vectors and comparison program |
| [bench](bench) | Shared timing harness and adapters |

## Tests

The [generator](tests/oracle/src/main.rs) calls Rust postcard 1.2.0 on 74,857 distinct inputs. For each input
the [driver](tests/vector_test/src/main.rs) compares four type choices. On success it checks the decoded value,
consumed length through the exact suffix, and the re-encoded field. It also appends the suffix to that encoding
and reads the result again.

| Type | Accepted | Rejected |
|:--|--:|--:|
| Unsigned 64-bit | 57,827 | 17,030 |
| Signed 64-bit | 57,827 | 17,030 |
| Byte sequence | 590 | 74,267 |
| UTF-8 string | 434 | 74,423 |

Cases include every one- and two-byte input, all possible tenth bytes after runs of `80` or `ff`, signed extrema,
redundant encodings, payloads crossing length boundaries and malformed UTF-8. This is a finite comparison.


### Planted bugs

Each row describes one temporary change to [the implementation](postcard/src/lib.rt). Every changed build
left a return contract open. The original and restored builds passed.

| Change | Contract that failed |
|:--|:--|
| Emit zero for every unsigned value | `to_allocvec_u64` |
| Limit reads to two groups | `take_from_bytes_u64` |
| Return zero on every single-byte read | `take_from_bytes_u64` |
| Drop the low bit for negative values | `to_allocvec_i64` |
| Swap the signs in the parity test | `take_from_bytes_i64` |
| Prefix every payload with length zero | `to_allocvec_bytes` |
| Reject payloads ending exactly at the input boundary | `take_from_bytes_bytes` |
| Write every string as empty | `to_allocvec_str` |
| Return the entire input as the suffix | `take_from_bytes_str` |
| Compute the final digit modulo 127 | `emit` |
| Multiply the higher digits by 127 | `scan` |

## Benchmarks

Nanoseconds per 1,000 unsigned field reads, best of nine runs of one million each. The two programs use
the [same loop](bench/src/times.rs) with fixed inputs and black boxes around the input and output.
These measurements used an AMD EPYC 7B12 Linux VM and rustc 1.97.1. Timings vary with the shared machine.

| Input size | Rattle | Rust LTO | Rust LTO with AVX2 |
|--:|--:|--:|--:|
| 1 byte | 1,458 | 1,227 | 929 |
| 3 bytes | 8,978 | 2,231 | 1,444 |
| 10 bytes | 32,094 | 6,421 | 4,115 |

Rattle was slower in all three cases. The single-byte case returns directly. Longer inputs go through
the recursive decoder and took six to eight times as long as Rust with AVX2 in this run.
To repeat on a CPU with AVX2, run

```bash
bazel run //bench
(cd bench/rust && CARGO_TARGET_DIR=target/vanilla cargo run --release)
(cd bench/rust && CARGO_TARGET_DIR=target/avx2 RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Why does decoding and writing a field again sometimes shorten it?**

Both `80 00` and `00` encode unsigned zero. The writer always chooses `00`.
Check the consumed prefix against the writer's result if a protocol needs a unique encoding.

**Does a successful read validate the whole packet?**

Only the requested field is checked. Interpret the rest using the schema or require an empty suffix.

**How does this relate to other varint libraries?**

See [varint in rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/varint)
and [leb128-rattle](https://github.com/jiayaoqijia/leb128-rattle/tree/6bc9b1ff9652f247ba8edd74f7b2a229f5b1965e).
Postcard uses ZigZag before unsigned encoding for signed 64-bit values. Signed LEB128 uses sign extension.

## Security

Read [SECURITY.md](SECURITY.md) for the private reporting channel and input policy.
This library is unaudited and unsuitable for production.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) lists the checks for changes to the codec and its proofs.

## License and credits

[GPL-3.0-only](LICENSE). The Postcard authors provide the format and the reference implementation used
in comparisons. See [THIRD_PARTY.md](THIRD_PARTY.md) for the sources and their licenses.
