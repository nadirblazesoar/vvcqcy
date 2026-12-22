// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Pure crate-internal numerical precision engines (ADR-010; `numerics ⊥ ast`).
//!
//! Houses the three numerical engines beneath `kernels` and `eval`:
//! - `exact`: 35-limb exact superaccumulator and arbitrary-precision dyadic (`2^-1074`) `BigInt` moments.
//! - `dd`: Certified 106-bit Double-Double arithmetic with automatic `exact` fallback.
//! - `qr`: Equilibrated Householder QR least-squares solvers.
//! - `regression`: Bareiss fraction-free exact `BigInt` OLS solvers.

pub(crate) mod dd;
pub(crate) mod exact;
pub(crate) mod qr;
pub(crate) mod regression;
