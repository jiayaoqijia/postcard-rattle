// Copyright 2026 The postcard-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use postcard::*;

fn length(file: &[u8], pos: &mut usize) -> usize {
    let i = *pos;
    *pos += 4;
    u32::from_le_bytes([file[i],file[i + 1],file[i + 2],file[i + 3]]) as usize
}

fn block<'a>(file: &'a [u8], pos: &mut usize) -> &'a [u8] {
    let size = length(file, pos);
    let i = *pos;
    *pos += size;
    &file[i..i + size]
}

fn main() {
    let file = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut pos = 0;
    let mut passed = 0;
    while pos < file.len() {
        let input = block(&file, &mut pos);
        let value = take_from_bytes_u64(input);
        let status = file[pos];
        pos += 1;
        assert!(value.is_some() == (status == 1));
        if let Some((v, tail)) = value {
            let count = length(&file, &mut pos);
            assert!(tail == &input[count..]);
            assert!(v.to_le_bytes().as_slice() == block(&file, &mut pos));
            let mut encoded = to_allocvec_u64(v);
            assert!(encoded.as_slice() == block(&file, &mut pos));
            encoded.extend_from_slice(tail);
            let (other, rest) = take_from_bytes_u64(encoded.as_slice()).unwrap();
            assert!(v == other && rest == tail);
        }
        passed += 1;
        let value = take_from_bytes_i64(input);
        let status = file[pos];
        pos += 1;
        assert!(value.is_some() == (status == 1));
        if let Some((v, tail)) = value {
            let count = length(&file, &mut pos);
            assert!(tail == &input[count..]);
            assert!(v.to_le_bytes().as_slice() == block(&file, &mut pos));
            let mut encoded = to_allocvec_i64(v);
            assert!(encoded.as_slice() == block(&file, &mut pos));
            encoded.extend_from_slice(tail);
            let (other, rest) = take_from_bytes_i64(encoded.as_slice()).unwrap();
            assert!(v == other && rest == tail);
        }
        passed += 1;
        let value = take_from_bytes_bytes(input);
        let status = file[pos];
        pos += 1;
        assert!(value.is_some() == (status == 1));
        if let Some((v, tail)) = value {
            let count = length(&file, &mut pos);
            assert!(tail == &input[count..]);
            assert!(v == block(&file, &mut pos));
            let mut encoded = to_allocvec_bytes(v);
            assert!(encoded.as_slice() == block(&file, &mut pos));
            encoded.extend_from_slice(tail);
            let (other, rest) = take_from_bytes_bytes(encoded.as_slice()).unwrap();
            assert!(v == other && rest == tail);
        }
        passed += 1;
        let value = take_from_bytes_str(input);
        let status = file[pos];
        pos += 1;
        assert!(value.is_some() == (status == 1));
        if let Some((v, tail)) = value {
            let count = length(&file, &mut pos);
            assert!(tail == &input[count..]);
            assert!(v.as_bytes() == block(&file, &mut pos));
            let mut encoded = to_allocvec_str(v);
            assert!(encoded.as_slice() == block(&file, &mut pos));
            encoded.extend_from_slice(tail);
            let (other, rest) = take_from_bytes_str(encoded.as_slice()).unwrap();
            assert!(v == other && rest == tail);
        }
        passed += 1;
    }
    assert!(passed == 299428);
    println!("vector_test: {} passed, 0 failed", passed);
}
