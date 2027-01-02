# p3109-format-cert

A named-format receipt for one IEEE P3109 draft descriptor.

IEEE P3109 is an Active PAR. It is not a published standard. The P3109/Public tables say they must not be used for conformance or compliance. This crate names the draft format and what was checked. It refuses a claim of `IEEE P3109 compliant`.

The receipt records bitwidth K, precision P, signedness, domain, rounding, saturation-versus-overflow, and conversion to a named IEEE format. The decision path is exact dyadic arithmetic through `dyadic-exact` 0.1.0. `determinism-cert` 0.1.3 re-derives a bitwise match between the claimed bytes and the recomputed bytes. `honest-core` 0.1.2 supplies the verdict vocabulary.

`dyadic-exact` already covers FP16, BF16, FP8, and NVFP4. This crate adds the parametric draft names those converters do not name.

FLoPS and FloatLib are the two Lean models of P3109 named beside this receipt. The crate does not reimplement FLoPS and does not invoke Lean. Those witness stages are CouldNotLook.

## What a stranger can verify

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Those commands re-derive:

- that Binary8p4se word `0x40` is the draft datum 1, and that this receipt Accepts;
- that a value outside the named format is refused;
- that the sentence `IEEE P3109 compliant` is refused;
- that a saturating overflow is the max-finite datum, not IEEE infinity;
- that IEEE binary16 bits `0x3C00` are not silently read as Binary16p11se value 1.

```rust
use p3109_format_cert::{clean_claim, issue, verify};

let certificate = issue(&clean_claim());
let report = verify(&certificate);
assert!(report.accepted());
assert!(certificate.receipt_text.contains("P3109 Active PAR"));
assert!(certificate.receipt_text.contains("Binary8p4se"));
assert!(!certificate
    .receipt_text
    .to_lowercase()
    .contains("compliant"));
```

## Limits

- Draft-format receipt. Not a conformance stamp.
- Interim public tables are decode oracles only. They are not a conformance oracle.
- FLoPS and FloatLib were not rebuilt here.
- Stochastic rounding is out of scope.
- MSRV 1.75, inherited from determinism-cert 0.1.3.
- `publish = false` at the 0.1.0 session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
