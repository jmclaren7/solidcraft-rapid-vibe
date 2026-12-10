//! A Thread feature may save `"tip": "end"` to chamfer only the free end the thread runs to
//! (away from where it starts). Older designs need no transformation: absent `tip`, `start` and
//! `both` retain their meaning. The last release warns about the newer format, opens what it can
//! read, and keeps features or values it cannot read when saving (`crates/doc/src/newer_file.rs`).
