//! Print fixture verdicts and kill holds with denominators.

use p3109_format_cert::{
    clean_claim, issue, score_claim_text, verify, BitFamily, Claim, Claimed, Operation, Refusal,
    Rounding, Saturation,
};

fn outside() -> Claim {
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

fn main() {
    let fixtures = [
        ("clean", clean_claim()),
        ("outside", outside()),
        ("compliant", {
            let mut c = clean_claim();
            c.sentence = "IEEE P3109 compliant".into();
            c
        }),
        (
            "format",
            Claim {
                named_format: "Binary17p4se".into(),
                bit_family: BitFamily::P3109Draft,
                rounding: Rounding::NearestTiesToEven,
                saturation: Saturation::SatFinite,
                operation: Operation::Decode {
                    word: 0x40,
                    claimed: Claimed::Finite { mant: 1, exp: 0 },
                },
                sentence: "named-format check".into(),
            },
        ),
        (
            "ieee",
            Claim {
                named_format: "Binary16p11se".into(),
                bit_family: BitFamily::P3109Draft,
                rounding: Rounding::NearestTiesToEven,
                saturation: Saturation::SatFinite,
                operation: Operation::Decode {
                    word: 0x3c00,
                    claimed: Claimed::Finite { mant: 1, exp: 0 },
                },
                sentence: "named-format check of draft Binary16p11se".into(),
            },
        ),
    ];

    let mut accepted = 0usize;
    let mut refused = 0usize;
    for (name, claim) in &fixtures {
        let cert = issue(claim);
        let report = verify(&cert);
        println!("{name}: {}", report.verdict.code());
        if report.accepted() {
            accepted += 1;
        } else {
            refused += 1;
        }
    }
    println!("Accept / attempted = {accepted}/{}", fixtures.len());
    println!("Refuse / attempted = {refused}/{}", fixtures.len());

    let kills = [
        (
            "K-OUTSIDE",
            verify(&issue(&outside())).verdict.refusal() == Some(Refusal::Evidence),
        ),
        (
            "K-COMPLIANT",
            score_claim_text("IEEE P3109 compliant").refusal() == Some(Refusal::UncertifiedClaim),
        ),
        ("K-CLEAN", verify(&issue(&clean_claim())).accepted()),
        (
            "K-DRAFT",
            !issue(&clean_claim())
                .receipt_text
                .to_lowercase()
                .contains("conformance verdict"),
        ),
        ("K-SAT", {
            let claim = Claim {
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
            };
            let cert = issue(&claim);
            verify(&cert).accepted() && !cert.receipt_text.contains("-> inf")
        }),
        (
            "K-FORMAT",
            verify(&issue(&Claim {
                named_format: "Binary17p4se".into(),
                bit_family: BitFamily::P3109Draft,
                rounding: Rounding::NearestTiesToEven,
                saturation: Saturation::SatFinite,
                operation: Operation::Decode {
                    word: 0x40,
                    claimed: Claimed::Finite { mant: 1, exp: 0 },
                },
                sentence: "named-format check".into(),
            }))
            .verdict
            .refusal()
                == Some(Refusal::Malformed),
        ),
        (
            "K-IEEE",
            verify(&issue(&Claim {
                named_format: "Binary16p11se".into(),
                bit_family: BitFamily::P3109Draft,
                rounding: Rounding::NearestTiesToEven,
                saturation: Saturation::SatFinite,
                operation: Operation::Decode {
                    word: 0x3c00,
                    claimed: Claimed::Finite { mant: 1, exp: 0 },
                },
                sentence: "named-format check of draft Binary16p11se".into(),
            }))
            .verdict
            .refusal()
                == Some(Refusal::Evidence),
        ),
    ];
    let holds = kills.iter().filter(|(_, ok)| *ok).count();
    for (name, ok) in kills {
        println!("{name}: {}", if ok { "holds" } else { "FAILS" });
    }
    println!("Kill holds / kills = {holds}/{}", kills.len());
}
