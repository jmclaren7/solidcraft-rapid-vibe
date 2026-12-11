//! A Revolve feature may save `"flip": true` to turn the opposite way round its axis
//! (the complementary arc for To Object, or the reversed direction for Angle / Two Sides).
//! Older designs need no transformation: absent `flip` defaults to `false`, preserving their
//! turn direction. The last release warns about the newer format, opens what it can read, and
//! keeps features or values it cannot read when saving (`crates/doc/src/newer_file.rs`).
