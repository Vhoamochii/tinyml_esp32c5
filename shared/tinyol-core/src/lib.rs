//! Loi dung chung cho ca PC (std) va ESP32-C5 (no_std).
#![no_std]

pub mod xor_tanh;
pub mod sample_queue;
pub mod mem_pool;
pub mod head_linear;
pub mod head_mlp;
pub mod head_quant;
pub mod int_kernels;
pub mod head_int;
pub mod epoch_fixture;
pub mod asm_replay;
pub mod learner;
pub mod label_cases;
pub mod feature_extract;
