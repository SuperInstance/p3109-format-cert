# RESULTS — p3109-format-cert 0.1.0

Measured on 2027-01-01 from `/home/proart/tmp/grok7-build/p3109-format-cert`.
Every rate is printed with its denominator.

The crate issues a named-format receipt for one IEEE P3109 draft descriptor.
P3109 is an Active PAR. This is a draft-format receipt, not a conformance stamp.
FLoPS and FloatLib were not rebuilt. Those witness stages are CouldNotLook.

## Gates

| Gate | Result |
|---|---|
| `cargo test` (stable rustc 1.99.1) | 15/15 passed (0 unit, 12 kill/integration, 1 table, 2 doctest) |
| `cargo +1.75.0 test` | 15/15 passed (0 unit, 12 kill/integration, 1 table, 2 doctest) |
| `cargo +1.101 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `PRE-REGISTRATION.md` sha256 re-check | `065a97568e2d409c90f9967ab0f0f90e2fe396ca28088104c1e1d3e977cc1450` matches `PRE-REGISTRATION.sha256` |

MSRV is 1.75, inherited from determinism-cert 0.1.3. dyadic-exact 0.1.0 requires rustc 1.74. `cargo +1.70.0 test` refused to build dyadic-exact 0.1.0.

## Fixture corpus

`cargo run --example summary` attempted 5/5 fixtures.

| Fixture | Re-derived verdict |
|---|---|
| `clean` | ACCEPT |
| `outside` | REFUSE-EVIDENCE |
| `compliant` | REFUSE-UNCERTIFIED-CLAIM |
| `format` | REFUSE-MALFORMED |
| `ieee` | REFUSE-EVIDENCE |

| Rate | Value |
|---|---|
| Accept / attempted | 1/5 |
| Refuse / attempted | 4/5 |
| Kill holds / kills | 7/7 |

The four Refuse fixtures are the seeded violators. They were recorded, not dropped.

## Kill battery

| Kill | Result |
|---|---|
| K-OUTSIDE | holds |
| K-COMPLIANT | holds |
| K-CLEAN | holds |
| K-DRAFT | holds |
| K-SAT | holds |
| K-FORMAT | holds |
| K-IEEE | holds |

## Interim-table decode agreement

Agreement with copied P3109/Public hexadecimal rows. Not a conformance result.

| Table | Matched / rows |
|---|---|
| Binary8p4se | 256/256 |
| Binary3p1se | 8/8 |
| Binary8p1uf | 256/256 |
| Binary4p2sf | 16/16 |
| Binary8p8uf | 256/256 |
| Total | 792/792 |

Pinned draft-table names: 504/504 generated from K=3..=16.

## Honest limits

- No IEEE P3109 compliance claim.
- Public tables were used only as draft decode oracles.
- FLoPS Lean rebuild: CouldNotLook.
- FloatLib Lean rebuild: CouldNotLook.
- Stochastic rounding: not implemented.
