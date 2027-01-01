//! # p3109-format-cert
//!
//! A named-format receipt for one IEEE P3109 draft descriptor: bitwidth K,
//! precision P, signedness, domain, rounding, saturation-versus-overflow, and
//! conversion to a named IEEE format. The decision path is exact dyadic /
//! integer. The receipt prints `P3109 Active PAR` and refuses any sentence of
//! the form `IEEE P3109 compliant`.
//!
//! P3109 is an Active PAR, not a published standard. Public tables say they
//! must not be used for conformance. This crate issues a draft-format receipt.
//!
//! FLoPS and FloatLib are named Lean models. This crate does not reimplement
//! them. Those witness stages are CouldNotLook.
//!
//! ```rust
//! use p3109_format_cert::{clean_claim, issue, verify};
//!
//! let certificate = issue(&clean_claim());
//! let report = verify(&certificate);
//! assert!(report.accepted());
//! assert!(certificate.receipt_text.contains("P3109 Active PAR"));
//! assert!(certificate.receipt_text.contains("Binary8p4se"));
//! assert!(!certificate.receipt_text.to_lowercase().contains("compliant"));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod compose;
pub mod decode;
pub mod format;
pub mod project;
pub mod receipt;

pub use compose::{bitwise_match, BitwiseReport};
pub use decode::{decode, encode_finite, fits_finite, max_finite, Datum, DecodeError};
pub use format::{parse_name, pinned_table_len, Descriptor, FormatError};
pub use honest_core::{Refusal, Verdict};
pub use project::{project, Projected, Rounding, Saturation};
pub use receipt::{
    clean_claim, issue, score_claim_text, verify, BitFamily, Certificate, Claim, Claimed,
    Operation, Report,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
