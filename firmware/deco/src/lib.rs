// `no_std` for microcontroller targets — no OS, no heap.
// `cfg_attr` lifts this restriction during `cargo test` so that test
// infrastructure (mockall, std collections) can link against std.
#![cfg_attr(not(test), no_std)]
#![allow(clippy::doc_overindented_list_items)]

pub mod entities;
pub mod usecases;
