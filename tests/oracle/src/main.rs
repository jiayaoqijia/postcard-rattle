// Copyright 2026 The postcard-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;
use postcard::{take_from_bytes, to_allocvec};

fn length(out: &mut Vec<u8>, n: usize) {
    out.extend(u32::try_from(n).unwrap().to_le_bytes());
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    length(out, bytes.len());
    out.extend(bytes);
}

fn main() {
    let mut inputs = BTreeSet::from([Vec::new()]);
    for b in 0..=255 {
        inputs.insert(vec![b]);
        for c in 0..=255 {
            inputs.insert(vec![b, c]);
        }
        for pad in [0x80, 0xff] {
            let mut v = vec![pad; 9];
            v.extend([b, 0x12, 0x34]);
            inputs.insert(v);
        }
    }
    for k in 0..=10 {
        let mut v = vec![0x80; k];
        inputs.insert(v.clone());
        v.push(0);
        inputs.insert(v);
    }
    for i in 0..64 {
        let n = 1u64 << i;
        for u in [n - 1, n, n + 1, !n] {
            let mut v = to_allocvec(&u).unwrap();
            v.extend([0x55, 0x88]);
            inputs.insert(v);
        }
    }
    for i in [i64::MIN, i64::MIN + 1, -64, -1, 0, 1, 63, 64, i64::MAX] {
        inputs.insert(to_allocvec(&i).unwrap());
    }
    let mut seed = 73u64;
    for _ in 0..8192 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        inputs.insert(to_allocvec(&seed).unwrap());
    }
    for n in [0usize, 1, 2, 3, 126, 127, 128, 129, 255, 256, 16383, 16384, 65536] {
        for payload in [vec![0xff; n], vec![b'a'; n], "→λ".repeat(n / 5).into_bytes()] {
            let mut wire = to_allocvec(payload.as_slice()).unwrap();
            inputs.insert(wire[..wire.len() - 1].to_vec());
            inputs.insert(wire.clone());
            wire.extend([0x80, 0x99]);
            inputs.insert(wire);
        }
    }
    for text in ["a\0b", "hello", "☀️", "中文", "👋"] {
        inputs.insert(to_allocvec(text).unwrap());
    }
    for bad in [&[0xc0, 0x80][..], &[0xed, 0xa0, 0x80], &[0xe2, 0x82], &[0xf4, 0x90, 0x80, 0x80]] {
        inputs.insert(to_allocvec(bad).unwrap());
    }
    let mut out = Vec::new();
    let mut counts = [0usize; 4];
    for bytes in &inputs {
        let b = bytes.as_slice();
        put(&mut out, b);
        macro_rules! record {
            ($t:ty, $index:expr, $view:expr) => {
                if let Ok((value, tail)) = take_from_bytes::<$t>(b) {
                    counts[$index] += 1;
                    out.push(1);
                    length(&mut out, b.len() - tail.len());
                    put(&mut out, &$view(value));
                    put(&mut out, &to_allocvec(&value).unwrap());
                } else {
                    out.push(0);
                }
            };
        }
        record!(u64, 0, u64::to_le_bytes);
        record!(i64, 1, i64::to_le_bytes);
        record!(&[u8], 2, <[u8]>::to_vec);
        record!(&str, 3, str::as_bytes);
    }
    println!("{} distinct inputs, successes {:?}", inputs.len(), counts);
    std::fs::write(std::env::args_os().nth(1).unwrap(), out).unwrap();
}
