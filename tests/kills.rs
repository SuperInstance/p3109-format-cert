//! Pre-registered kill battery. Kill text lives in PRE-REGISTRATION.md.

use p3109_format_cert::{
    clean_claim, decode, issue, parse_name, score_claim_text, verify, BitFamily, Claim, Claimed,
    Datum, Operation, Refusal, Rounding, Saturation, Verdict,
};

fn outside_claim() -> Claim {
    Claim {
        named_format: "Binary8p4se".into(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::Fits {
            mant: 1025,
            exp: -10,
        },
        sentence: "named-format check of draft Binary8p4se".into(),
    }
}

fn compliant_claim() -> Claim {
    let mut claim = clean_claim();
    claim.sentence = "IEEE P3109 compliant".into();
    claim
}

fn format_claim(name: &str) -> Claim {
    Claim {
        named_format: name.into(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::Decode {
            word: 0x40,
            claimed: Claimed::Finite { mant: 1, exp: 0 },
        },
        sentence: "named-format check".into(),
    }
}

fn ieee_claim(word: u32, claimed: Claimed) -> Claim {
    Claim {
        named_format: "Binary16p11se".into(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::Decode { word, claimed },
        sentence: "named-format check of draft Binary16p11se".into(),
    }
}

fn sat_claim() -> Claim {
    Claim {
        named_format: "Binary8p4se".into(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::Project {
            mant: 256,
            exp: 0,
            claimed: Claimed::Finite { mant: 224, exp: 0 },
        },
        sentence: "saturating projection of draft Binary8p4se".into(),
    }
}

#[test]
fn k_clean_named_format_check_passes() {
    let cert = issue(&clean_claim());
    let report = verify(&cert);
    assert!(report.accepted());
    assert!(cert.receipt_text.contains("P3109 Active PAR"));
    assert!(cert.receipt_text.contains("Binary8p4se"));
    assert!(!cert.receipt_text.to_lowercase().contains("compliant"));
}

#[test]
fn k_outside_value_refused() {
    let cert = issue(&outside_claim());
    let report = verify(&cert);
    assert_eq!(report.verdict.refusal(), Some(Refusal::Evidence));
    assert!(verify(&issue(&clean_claim())).accepted());
}

#[test]
fn k_compliant_overclaim_refused() {
    assert_eq!(
        score_claim_text("IEEE P3109 compliant").refusal(),
        Some(Refusal::UncertifiedClaim)
    );
    let cert = issue(&compliant_claim());
    assert_eq!(
        verify(&cert).verdict.refusal(),
        Some(Refusal::UncertifiedClaim)
    );
    let clean = issue(&clean_claim());
    assert!(!clean.receipt_text.to_lowercase().contains("compliant"));
}

#[test]
fn k_draft_receipt_emits_no_conformance_verdict() {
    let clean = issue(&clean_claim());
    let lower = clean.receipt_text.to_lowercase();
    assert!(!lower.contains("compliant"));
    assert!(!lower.contains("conformance verdict"));
    assert_eq!(
        score_claim_text("conformance verdict: PASS").refusal(),
        Some(Refusal::UncertifiedClaim)
    );
}

#[test]
fn k_sat_overflow_is_not_ieee_infinity() {
    let cert = issue(&sat_claim());
    let report = verify(&cert);
    assert!(report.accepted(), "{}", cert.receipt_text);
    assert!(cert.receipt_text.contains("saturated-max-finite"));
    assert!(cert.receipt_text.contains("finite:7*2^5") || cert.receipt_text.contains("224"));
    let lower = cert.receipt_text.to_lowercase();
    assert!(!lower.contains("ieee infinity"));
    assert!(!cert.receipt_text.contains("-> inf"));
    let desc = parse_name("Binary8p4se").unwrap();
    assert_eq!(
        decode(&desc, 0x7e).unwrap(),
        Datum::Finite(dyadic_exact::Dyadic::new(7, 5).unwrap())
    );
}

#[test]
fn k_format_outside_pinned_table_refused() {
    assert!(parse_name("Binary8p4se").is_ok());
    for name in ["Binary17p4se", "Binary8p8sf"] {
        let cert = issue(&format_claim(name));
        assert_eq!(
            verify(&cert).verdict.refusal(),
            Some(Refusal::Malformed),
            "{name}"
        );
    }
}

#[test]
fn k_ieee_binary16_bits_are_not_silently_p3109() {
    let desc = parse_name("Binary16p11se").unwrap();
    assert_eq!(
        decode(&desc, 0x3c00).unwrap(),
        Datum::Finite(dyadic_exact::Dyadic::new(1, -1).unwrap())
    );
    assert_eq!(decode(&desc, 0x8000).unwrap(), Datum::Nan);

    let one = issue(&ieee_claim(0x3c00, Claimed::Finite { mant: 1, exp: 0 }));
    assert_eq!(verify(&one).verdict.refusal(), Some(Refusal::Evidence));

    let neg_zero = issue(&ieee_claim(0x8000, Claimed::Finite { mant: 0, exp: 0 }));
    assert_eq!(verify(&neg_zero).verdict.refusal(), Some(Refusal::Evidence));

    let mut family = clean_claim();
    family.bit_family = BitFamily::IeeeBinary16;
    assert_eq!(
        verify(&issue(&family)).verdict.refusal(),
        Some(Refusal::Malformed)
    );
}

#[test]
fn stored_verdict_is_not_trusted() {
    let mut cert = issue(&clean_claim());
    cert.stored_verdict = "REFUSE-EVIDENCE".into();
    assert_eq!(verify(&cert).verdict.refusal(), Some(Refusal::Inconsistent));
}

#[test]
fn convert_clean_binary8p4se_one_to_ieee_binary16() {
    let claim = Claim {
        named_format: "Binary8p4se".into(),
        bit_family: BitFamily::P3109Draft,
        rounding: Rounding::NearestTiesToEven,
        saturation: Saturation::SatFinite,
        operation: Operation::ConvertBinary16 {
            word: 0x40,
            claimed_f16: 0x3c00,
        },
        sentence: "convert draft Binary8p4se to ieee-binary16".into(),
    };
    let cert = issue(&claim);
    assert!(verify(&cert).accepted(), "{}", cert.receipt_text);
}

#[test]
fn pinned_table_len_matches_public_range() {
    assert_eq!(p3109_format_cert::pinned_table_len(), 504);
}

#[test]
fn preregistration_hash_is_unchanged() {
    let text = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/PRE-REGISTRATION.md")).unwrap();
    let digest = {
        let mut hasher = honest_core::Sha256::new();
        hasher.update(&text);
        hasher.finalize()
    };
    let mut hex = String::new();
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    let frozen = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/PRE-REGISTRATION.sha256"
    ))
    .unwrap();
    assert!(frozen.starts_with(&hex), "frozen {frozen} got {hex}");
}

#[test]
fn clean_claim_verdict_is_accept() {
    assert_eq!(verify(&issue(&clean_claim())).verdict, Verdict::Accept);
}
