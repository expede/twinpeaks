//! Compare `twinpeaks` on main ("Alex") with the single-root variant of the
//! twin-peaks-tweaks spike.
//!
//! Both sides use the same BLAKE3 domain hashes, 16-octet GGM seeds and
//! Ed25519 code (twinpeaks' own exports), so the differences measured here
//! come from the designs, not from the primitives. `README.md` describes the
//! method, the workloads and what each number means.
//!
//! Each design has two layers:
//!
//! - a _structural_ cost model ([`alex::Model`], [`single_root::shape`]) that
//!   counts digests, seeds and signatures exactly and scales to 2^64 leaves;
//! - a _concrete_ implementation that hashes, signs and verifies (the
//!   `twinpeaks` crate itself, and [`single_root::Writer`]), used by the
//!   benches and by tests that pin the structural counts to real bytes.

pub mod alex;
pub mod concrete;
pub mod cost;
pub mod index;
pub mod interval;
pub mod layouts;
pub mod rng;
pub mod single_root;
pub mod wire;
pub mod workload;
