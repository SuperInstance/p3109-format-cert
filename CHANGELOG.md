# Changelog

## 0.1.0 — 2027-01-01

- Named-format receipt for one IEEE P3109 draft descriptor.
- Exact dyadic decode of the pinned interim public-table names, K=3..=16.
- Re-derived check that a claimed value or operation fits the named format.
- Conversion of a finite draft datum to IEEE binary16 through dyadic-exact 0.1.0.
- SatFinite overflow recorded as max-finite, not IEEE infinity.
- `IEEE P3109 compliant` refused. Receipt names the draft and the check.
- determinism-cert 0.1.3 bitwise re-derive; honest-core 0.1.2 verdicts.
- FLoPS and FloatLib witness stages recorded as CouldNotLook.
- Pre-registered kills K-OUTSIDE, K-COMPLIANT, K-CLEAN, K-DRAFT, K-SAT, K-FORMAT, K-IEEE.
- MSRV 1.75. `publish = false`.
