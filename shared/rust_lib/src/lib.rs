//! shared/rust_lib - the Rust-side counterpart to shared/python_lib/.
//! Track 2 [Backend] "shared/ cross-language library" (SENTI_TODO.md's
//! Open Items section) - first slice covered Python only; this closes the
//! Rust side, reading the exact same shared/schemas/*.json files rather
//! than a second, possibly-drifted copy.
//!
//! Embeds the JSON at compile time via include_str! (rather than a
//! runtime file read, which is what the Python side does out of
//! necessity - Rust doesn't need that indirection since the schema files
//! live in the same repo and are read once at build time, not per-process
//! startup).

pub mod intent;
pub mod tool_names;
