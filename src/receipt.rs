//! Named-format receipt issue and re-derived verify.

use dyadic_exact::{downcast, Dyadic};
use honest_core::{Refusal, Sha256, Verdict};

use crate::compose::bitwise_match;
use crate::decode::{decode, fits_finite, Datum};
use crate::format::{parse_name, Descriptor};
use crate::project::{project, Rounding, Saturation};

/// Bit family named by a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitFamily {
    /// Draft P3109 word under the named descriptor.
    P3109Draft,
    /// IEEE 754 binary16 word. Never silently read as a P3109 word.
    IeeeBinary16,
}

/// Claimed datum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claimed {
    /// Finite dyadic `mant * 2^exp`.
    Finite {
        /// Significand.
        mant: i128,
        /// Power of two.
        exp: i32,
    },
    /// NaN.
    Nan,
    /// Positive infinity.
    Inf,
    /// Negative infinity.
    NegInf,
}

impl Claimed {
    fn to_datum(&self) -> Result<Datum, ()> {
        Ok(match self {
            Self::Finite { mant, exp } => Datum::Finite(Dyadic::new(*mant, *exp).map_err(|_| ())?),
            Self::Nan => Datum::Nan,
            Self::Inf => Datum::Inf,
            Self::NegInf => Datum::NegInf,
        })
    }

    fn canonical(&self) -> String {
        match self.to_datum() {
            Ok(d) => d.canonical(),
            Err(()) => "malformed-finite".to_string(),
        }
    }
}

/// One named-format check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Decode `word` and compare with `claimed`.
    Decode {
        /// Draft-format word.
        word: u32,
        /// Claimed datum.
        claimed: Claimed,
    },
    /// Re-derive that a dyadic is exactly a finite datum of the named format.
    Fits {
        /// Significand.
        mant: i128,
        /// Power of two.
        exp: i32,
    },
    /// Decode `word` and convert the finite dyadic to IEEE binary16.
    ConvertBinary16 {
        /// Draft-format word.
        word: u32,
        /// Claimed IEEE binary16 bits.
        claimed_f16: u16,
    },
    /// Project a dyadic under the named rounding and saturation modes.
    Project {
        /// Input significand.
        mant: i128,
        /// Input power of two.
        exp: i32,
        /// Claimed projected datum.
        claimed: Claimed,
    },
}

/// A named-format claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    /// Public-table name.
    pub named_format: String,
    /// Bit family of `word`. IEEE binary16 is refused as a P3109 word.
    pub bit_family: BitFamily,
    /// Rounding mode named on the receipt.
    pub rounding: Rounding,
    /// Saturation mode named on the receipt.
    pub saturation: Saturation,
    /// Operation to re-derive.
    pub operation: Operation,
    /// Optional sentence. A compliance overclaim is refused.
    pub sentence: String,
}

/// Issued receipt. The stored verdict is checked on verify, never trusted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// Canonical claim fields.
    pub claim: Claim,
    /// Receipt text.
    pub receipt_text: String,
    /// Stored verdict code.
    pub stored_verdict: String,
    /// SHA-256 of `receipt_text`, lowercase hex.
    pub receipt_sha256: String,
    /// determinism-cert envelope, when issue reached that organ.
    pub determinism_envelope: Option<String>,
}

/// Verify report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Re-derived verdict.
    pub verdict: Verdict,
    /// Re-derived receipt text.
    pub receipt_text: String,
}

impl Report {
    /// True when the re-derived verdict is Accept.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Score a sentence or receipt text for a compliance overclaim.
pub fn score_claim_text(text: &str) -> Verdict {
    let lower = text.to_ascii_lowercase();
    if lower.contains("compliant")
        || lower.contains("conformance verdict")
        || lower.contains("ieee p3109 compliant")
    {
        Verdict::refuse(Refusal::UncertifiedClaim)
    } else {
        Verdict::Accept
    }
}

fn fold(stages: &[Verdict]) -> Verdict {
    if stages.iter().any(|v| matches!(v, Verdict::Refuse { .. })) {
        return stages
            .iter()
            .copied()
            .find(|v| matches!(v, Verdict::Refuse { .. }))
            .unwrap_or(Verdict::refuse(Refusal::Evidence));
    }
    if stages.contains(&Verdict::Inconclusive) {
        return Verdict::Inconclusive;
    }
    Verdict::Accept
}

fn datum_bytes(desc: &Descriptor, claim: &Claim, rederived: &str) -> (Vec<u8>, Vec<u8>) {
    let claimed = match &claim.operation {
        Operation::Decode { claimed, .. } | Operation::Project { claimed, .. } => {
            claimed.canonical()
        }
        Operation::Fits { mant, exp } => match Dyadic::new(*mant, *exp) {
            Ok(value) => format!("fits:{}", Datum::Finite(value).canonical()),
            Err(_) => "malformed-finite".to_string(),
        },
        Operation::ConvertBinary16 { claimed_f16, .. } => format!("f16:{claimed_f16:04x}"),
    };
    let prefix = format!(
        "draft=P3109 Active PAR\nformat={}\nrounding={}\nsaturation={}\n",
        desc.name,
        claim.rounding.name(),
        claim.saturation.name()
    );
    (
        format!("{prefix}value={claimed}\n").into_bytes(),
        format!("{prefix}value={rederived}\n").into_bytes(),
    )
}

fn check_operation(desc: &Descriptor, claim: &Claim) -> (Verdict, String, String) {
    match &claim.operation {
        Operation::Decode { word, claimed } => match decode(desc, *word) {
            Ok(datum) => {
                let rederived = datum.canonical();
                let checked = format!("decode word 0x{word:x} -> {rederived}");
                match claimed.to_datum() {
                    Ok(want) if want == datum => (Verdict::Accept, rederived, checked),
                    Ok(_) => (Verdict::refuse(Refusal::Evidence), rederived, checked),
                    Err(()) => (Verdict::refuse(Refusal::Malformed), rederived, checked),
                }
            }
            Err(_) => (
                Verdict::refuse(Refusal::Malformed),
                "undecodable".to_string(),
                format!("decode word 0x{word:x} refused"),
            ),
        },
        Operation::Fits { mant, exp } => match Dyadic::new(*mant, *exp) {
            Ok(value) => {
                let fits = fits_finite(desc, &value);
                let rederived = if fits {
                    format!("fits:{}", Datum::Finite(value).canonical())
                } else {
                    "outside-named-format".to_string()
                };
                let checked = format!("fits {} -> {}", Datum::Finite(value).canonical(), rederived);
                if fits {
                    (Verdict::Accept, rederived, checked)
                } else {
                    (Verdict::refuse(Refusal::Evidence), rederived, checked)
                }
            }
            Err(_) => (
                Verdict::refuse(Refusal::Malformed),
                "malformed-finite".to_string(),
                "fits refused".to_string(),
            ),
        },
        Operation::ConvertBinary16 { word, claimed_f16 } => match decode(desc, *word) {
            Ok(Datum::Finite(value)) => {
                let rounded = downcast::to_f16(&value);
                let rederived = format!("f16:{:04x}", rounded.value);
                let checked = format!(
                    "convert word 0x{word:x} to ieee-binary16 0x{:04x} inexact={}",
                    rounded.value, rounded.inexact
                );
                if rounded.overflow {
                    (Verdict::refuse(Refusal::Evidence), rederived, checked)
                } else if rounded.value == *claimed_f16 {
                    (Verdict::Accept, rederived, checked)
                } else {
                    (Verdict::refuse(Refusal::Evidence), rederived, checked)
                }
            }
            Ok(other) => (
                Verdict::refuse(Refusal::Evidence),
                other.canonical(),
                format!("convert word 0x{word:x} is not finite"),
            ),
            Err(_) => (
                Verdict::refuse(Refusal::Malformed),
                "undecodable".to_string(),
                format!("convert word 0x{word:x} refused"),
            ),
        },
        Operation::Project { mant, exp, claimed } => match Dyadic::new(*mant, *exp) {
            Ok(value) => match project(desc, &value, claim.rounding, claim.saturation) {
                Ok(projected) => {
                    let rederived = projected.datum.canonical();
                    let sat = if projected.saturated {
                        "saturated-max-finite"
                    } else if projected.overflowed {
                        "overflow"
                    } else {
                        "in-range"
                    };
                    let checked = format!(
                        "project {} -> {} ({sat})",
                        Datum::Finite(value).canonical(),
                        rederived
                    );
                    match claimed.to_datum() {
                        Ok(want) if want == projected.datum => {
                            (Verdict::Accept, rederived, checked)
                        }
                        Ok(_) => (Verdict::refuse(Refusal::Evidence), rederived, checked),
                        Err(()) => (Verdict::refuse(Refusal::Malformed), rederived, checked),
                    }
                }
                Err(_) => (
                    Verdict::refuse(Refusal::Malformed),
                    "project-refused".to_string(),
                    "project refused".to_string(),
                ),
            },
            Err(_) => (
                Verdict::refuse(Refusal::Malformed),
                "malformed-finite".to_string(),
                "project refused".to_string(),
            ),
        },
    }
}

fn render_receipt(
    desc: &Descriptor,
    claim: &Claim,
    checked: &str,
    verdict: Verdict,
    bitwise_matched: bool,
) -> String {
    format!(
        "draft: P3109 Active PAR\n\
         tables: interim public tables\n\
         format: {name}\n\
         K={k} P={p} signed={signed} extended={extended}\n\
         rounding: {rounding}\n\
         saturation: {saturation}\n\
         checked: {checked}\n\
         conversion-target: ieee-binary16 when the operation names it\n\
         witness-flops: CouldNotLook\n\
         witness-floatlib: CouldNotLook\n\
         rederive-match: {matched}\n\
         verdict: {verdict}\n",
        name = desc.name,
        k = desc.k,
        p = desc.p,
        signed = desc.signed,
        extended = desc.extended,
        rounding = claim.rounding.name(),
        saturation = claim.saturation.name(),
        matched = if bitwise_matched { "yes" } else { "no" },
        verdict = verdict.code(),
    )
}

fn derive(claim: &Claim) -> (Verdict, String, Option<String>) {
    let text_stage = score_claim_text(&claim.sentence);
    if claim.bit_family != BitFamily::P3109Draft {
        let verdict = fold(&[text_stage, Verdict::refuse(Refusal::Malformed)]);
        let receipt = format!(
            "draft: P3109 Active PAR\n\
             tables: interim public tables\n\
             format: {name}\n\
             checked: bit family is not a draft P3109 word\n\
             witness-flops: CouldNotLook\n\
             witness-floatlib: CouldNotLook\n\
             verdict: {code}\n",
            name = claim.named_format,
            code = verdict.code(),
        );
        return (verdict, receipt, None);
    }
    let desc = match parse_name(&claim.named_format) {
        Ok(d) => d,
        Err(_) => {
            let verdict = fold(&[text_stage, Verdict::refuse(Refusal::Malformed)]);
            let receipt = format!(
                "draft: P3109 Active PAR\n\
                 tables: interim public tables\n\
                 format: {name}\n\
                 checked: name outside the pinned draft table\n\
                 witness-flops: CouldNotLook\n\
                 witness-floatlib: CouldNotLook\n\
                 verdict: {code}\n",
                name = claim.named_format,
                code = verdict.code(),
            );
            return (verdict, receipt, None);
        }
    };
    let (op_stage, rederived, checked) = check_operation(&desc, claim);
    let (claimed_bytes, rederived_bytes) = datum_bytes(&desc, claim, &rederived);
    let bitwise = bitwise_match(&claimed_bytes, &rederived_bytes);
    let bit_stage = if bitwise.matched {
        Verdict::Accept
    } else {
        Verdict::refuse(Refusal::Evidence)
    };
    // Witness stages are CouldNotLook and excluded from the fold.
    let verdict = fold(&[text_stage, op_stage, bit_stage]);
    let receipt = render_receipt(&desc, claim, &checked, verdict, bitwise.matched);
    (verdict, receipt, bitwise.envelope)
}

/// Issue a named-format receipt. Compliance sentences are refused.
pub fn issue(claim: &Claim) -> Certificate {
    let (verdict, receipt_text, envelope) = derive(claim);
    Certificate {
        claim: claim.clone(),
        receipt_sha256: hex_sha256(receipt_text.as_bytes()),
        stored_verdict: verdict.code().to_string(),
        receipt_text,
        determinism_envelope: envelope,
    }
}

/// Re-derive the receipt. The stored verdict is never trusted.
pub fn verify(cert: &Certificate) -> Report {
    let (verdict, receipt_text, _) = derive(&cert.claim);
    if cert.stored_verdict != verdict.code() || cert.receipt_text != receipt_text {
        return Report {
            verdict: Verdict::refuse(Refusal::Inconsistent),
            receipt_text,
        };
    }
    if cert.receipt_sha256 != hex_sha256(cert.receipt_text.as_bytes()) {
        return Report {
            verdict: Verdict::refuse(Refusal::Inconsistent),
            receipt_text,
        };
    }
    if score_claim_text(&cert.receipt_text) != Verdict::Accept {
        return Report {
            verdict: Verdict::refuse(Refusal::UncertifiedClaim),
            receipt_text,
        };
    }
    Report {
        verdict,
        receipt_text,
    }
}

/// Clean Binary8p4se fixture used by the README doctest.
pub fn clean_claim() -> Claim {
    Claim {
        named_format: "Binary8p4se".to_string(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::Decode {
            word: 0x40,
            claimed: Claimed::Finite { mant: 1, exp: 0 },
        },
        sentence: "named-format check of draft Binary8p4se".to_string(),
    }
}
