// Copyright 2026 The postcard-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;


fn main() {
    times::all();
}
fn parse(data: &[u8]) -> u64 {
    postcard::take_from_bytes::<u64>(data).unwrap().0
}
