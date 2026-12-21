# Proof boundary

## What the fields mean

The [Postcard wire format](https://github.com/jamesmunns/postcard/blob/f02e1047fb7fcab023000aa63ffca06fea44836e/spec/src/wire-format.md)
uses base 128 with low digits first for 64-bit integers. Bit seven requests another byte. A tenth byte can
only contribute one bit. The format permits redundant digits within these limits. The first zero continuation
bit ends the field. Every byte after it belongs to the caller.

The [model](postcard/specs/Lib.antt) treats byte sequences as lists of natural numbers. In the public API, Rust
types supply the byte bounds and the signed and unsigned integer ranges. The following is a manual review of the
model against the format. No theorem derives these definitions from the published prose.

- `digits` emits a terminal digit below 128 or a marked digit and the quotient's digits. The parameter
  `more` counts available bytes *after* the current byte. Nine at entry permits ten bytes in total.
  The zero case takes the remainder modulo 128. On a legal path from a 64-bit value the quotient at
  that point is already at most one.
- `scan` returns the first value and its exact suffix. Empty input fails. It accepts a terminating
  byte below 128 before the tenth position. At the tenth position only zero or one succeeds.
  For a continued digit, `lift_digit` multiplies the higher digits' value by 128 and adds the low digit.
  It refuses a higher part at least 2⁵⁷. This makes the combination safe even when the private scan
  runs with a different byte budget. Every fitting unsigned value passes that test.
- `zig` maps a nonnegative integer n to 2n and a negative integer −1−n to 2n+1. `zag` uses the
  low bit to reverse that choice. The implementation computes −1−value on the negative branch,
  so it also handles the most negative signed integer.
- `frame` prefixes a byte string with its byte count. `payload` requires the complete declared number
  of bytes before splitting the remaining input. These are 64-bit lengths on the declared target.
- Text has the same wire representation. Successful decoding additionally requires Rattle's
  `IsUtf8` predicate on the payload alone. The bytes in the suffix need no validation as text.

## Public contracts

The [implementation](postcard/src/lib.rt) is total. None of its public operations has a caller precondition.
The writers specify the whole list of output bytes. Each unsigned and byte reader fixes the decision and both
components of a successful result. On signed success an unsigned witness fixes the signed value by `zag`.
On failure unsigned decoding must also fail. Text success identifies the exact split and valid payload.
On text failure, any successful byte split must have invalid UTF-8. Thus the reader cannot reject a complete,
valid string. The returned slices borrow from the input. Their models describe contents and do not state
pointer identities.

The [termination measures](postcard/proofs/Invariants.antt) for the two private recursive functions count
the remaining additional groups. Each recursive call follows a nonzero test and subtracts one.
The Rust oracle, benchmark, comparison driver and printing in the example have no functional correctness claims.

## Why the suffix survives

The [laws](postcard/specs/Laws.antt) prove more than conformance to the two separate definitions.

1. With k extra digits available, `back` covers n below both 2⁶⁴ and 2 × 128ᵏ. At k = 0 the emitted byte
   is zero or one. Otherwise a large n passes its quotient to the induction hypothesis. The quotient fits the
   smaller bound and multiplying by 128 and adding the remainder gives n. The hypothesis preserves every suffix.
2. At k = 9 the two bounds coincide. `readback` therefore covers all unsigned 64-bit values.
   The separate `signed` theorem proves the inverse of ZigZag on mathematical integers.
3. For any payload with a 64-bit length, apply `readback` to the count with the payload and suffix after it.
   Taking and dropping exactly the payload length gives the payload and original suffix. This is `recover`.
4. The [client](example/src/main.rt) uses the actual byte writer and reader. Its contract requires success and
   recovery of the original bytes with *any* trailing data.

These laws go from values to bytes and back. Nonminimal integer encodings can change when re-encoded.

## Trust and limits

The checker, compiler and runtime assumptions are those of the
[Rattle threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
The proofs assume sufficient resources and a supported x86-64 Linux environment. They give no timing, allocation,
protocol authenticity or whole-message guarantee. The Rust comparison covers finite samples.
Only an ordinary successful Bazel build checks the whole program. This port is unaudited research.
