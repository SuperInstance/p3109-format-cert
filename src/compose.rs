//! determinism-cert bitwise re-derivation of claimed versus recomputed bytes.

use determinism_cert::cert::{issue, verify};
use determinism_cert::json::Json;
use determinism_cert::sha256::sha256_hex;

/// Outcome of the composed bitwise certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitwiseReport {
    /// True when issue and verify both succeed and the re-derived decision is PASS.
    pub matched: bool,
    /// Canonical envelope JSON, when issue succeeded.
    pub envelope: Option<String>,
    /// Error text when the composed organ refused the body.
    pub error: Option<String>,
}

fn jstr(s: &str) -> Json {
    Json::Str(s.to_string())
}

fn device(id: &str, digest: &str) -> Json {
    Json::Obj(vec![
        ("id".into(), jstr(id)),
        ("output_sha256".into(), jstr(digest)),
        ("platform".into(), jstr("p3109-format-cert exact re-derive")),
    ])
}

/// Issue and verify a bitwise certificate that claimed bytes equal re-derived bytes.
pub fn bitwise_match(claimed: &[u8], rederived: &[u8]) -> BitwiseReport {
    let claimed_hex = sha256_hex(claimed);
    let rederived_hex = sha256_hex(rederived);
    let count = claimed.len().max(rederived.len()) as i128;
    let body = Json::Obj(vec![
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), jstr("p3109-named-format")),
                ("dtype".into(), jstr("bytes")),
                ("count".into(), Json::Int(count)),
                ("by_construction".into(), Json::Bool(true)),
            ]),
        ),
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), jstr("bitwise")),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "devices".into(),
            Json::Arr(vec![
                device("claimed", &claimed_hex),
                device("rederived", &rederived_hex),
            ]),
        ),
        ("fixture_kind".into(), jstr("synthetic")),
    ]);
    match issue(&body) {
        Ok((env, _)) => {
            let report = verify(&env);
            let matched = report.ok && report.decision.as_deref() == Some("PASS");
            BitwiseReport {
                matched,
                envelope: Some(env.canonical()),
                error: if matched {
                    None
                } else {
                    Some(report.errors.join("; "))
                },
            }
        }
        Err(e) => BitwiseReport {
            matched: false,
            envelope: None,
            error: Some(e),
        },
    }
}
