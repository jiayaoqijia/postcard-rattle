# Security

This research prototype is unaudited. Keep it out of production. Use
[private reporting](https://github.com/jiayaoqijia/postcard-rattle/security/advisories/new)
for a suspected security problem. Include the library and toolchain commits, minimal synthetic input,
the actual result and the expected behavior. Omit real payloads, personal data, credentials and secrets.
Keep sensitive reports out of public issues.

## Input policy

- Choose the type before calling a reader. The bytes have no type tag.
- Reject a nonempty remainder if your message should end after a single field.
- Apply your own size and resource limits before buffering messages or allocating output.
- The readers accept nonminimal integer and length encodings within the 64-bit limits. Protocols that
  require canonical encodings must compare the consumed prefix against a new encoding.
- Strings get a UTF-8 validity check. Applications must enforce their own Unicode and naming policies.
- These functions do no authentication or integrity checking. Timing and resource limits are outside the proof.

Read [the proof boundary](SOUNDNESS.md) before using this code in experiments.
