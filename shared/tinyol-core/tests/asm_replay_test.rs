// Test doc lap cho module asm_replay (replay sampler bang RISC-V integer asm).
// Chay tren PC (x86_64) de kiem chung logic truoc khi tich hop vao firmware.
// Moi test so sanh voi ban tham chieu pure Rust de dam bao parity bit-exact.

use tinyol_core::asm_replay::{asm_select_index, asm_xorshift32};

// Ban tham chieu pure Rust cua xorshift32, dung de doi chieu ket qua.
fn ref_xorshift32(s: u32) -> u32 {
    let mut x = s;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    x
}

// --- Nhom happy path ---

#[test]
fn test_xorshift_known_vector() {
    // Gia tri ky vong tinh tay: 1 -> 8193 -> 8193 -> 270369
    let mut s = 1u32;
    let out = asm_xorshift32(&mut s);
    assert_eq!(out, 270369, "expected=270369, actual={}", out);
    assert_eq!(s, out);
}

#[test]
fn test_xorshift_matches_reference_sequence() {
    let mut s = 0xDEAD_BEEFu32;
    let mut r = 0xDEAD_BEEFu32;
    for _ in 0..100 {
        let out = asm_xorshift32(&mut s);
        r = ref_xorshift32(r);
        assert_eq!(out, r);
        assert_eq!(s, r);
    }
}

#[test]
fn test_select_matches_reference_sequence() {
    let mut sa = 12345u32;
    let mut sr = 12345u32;
    for _ in 0..50 {
        let idx = asm_select_index(7, &mut sa);
        sr = ref_xorshift32(sr);
        assert_eq!(idx, sr % 7);
        assert_eq!(sa, sr);
    }
}

// --- Nhom edge case ---

#[test]
fn test_xorshift_zero_fixed_point() {
    // Seed 0 la diem bat dong cua xorshift: phai giu nguyen 0
    let mut s = 0u32;
    assert_eq!(asm_xorshift32(&mut s), 0);
    assert_eq!(s, 0);
}

#[test]
fn test_xorshift_max_seed_wraps_without_panic() {
    // Seed lon nhat: phep shift phai bao quanh (wrapping), khong panic
    let mut s = u32::MAX;
    let out = asm_xorshift32(&mut s);
    assert_eq!(out, ref_xorshift32(u32::MAX));
    assert_eq!(s, out);
}

#[test]
fn test_select_count_one_always_zero() {
    let mut s = 42u32;
    for _ in 0..10 {
        assert_eq!(asm_select_index(1, &mut s), 0);
    }
}

#[test]
fn test_select_range_bounds() {
    let mut s = 777u32;
    for _ in 0..200 {
        let idx = asm_select_index(6, &mut s);
        assert!(idx < 6, "idx={} vuot ngoai khoang [0,6)", idx);
    }
}

#[test]
fn test_select_state_written_back() {
    let mut s = 999u32;
    let _ = asm_select_index(10, &mut s);
    assert_eq!(s, ref_xorshift32(999));
}

// --- Nhom error path ---

#[test]
#[should_panic(expected = "count phai lon hon 0")]
fn test_select_zero_count_panics() {
    let mut s = 5u32;
    let _ = asm_select_index(0, &mut s);
}
