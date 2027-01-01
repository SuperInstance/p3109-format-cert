# PRE-REGISTRATION — p3109-format-cert 0.1.0

Frozen before the first `cargo test`. Kill text is not retuned after this file is hashed.

The crate issues a named-format receipt for one IEEE P3109 draft descriptor: bitwidth K, precision P, signedness, domain, rounding, saturation-versus-overflow, and conversion to a named IEEE format. The decision path is exact dyadic / integer via dyadic-exact 0.1.0. The receipt prints `P3109 Active PAR` and `interim public tables`. A claim of `IEEE P3109 compliant` is refused. The standard is an Active PAR, not a published standard. Public tables say they must not be used for conformance. This crate emits a draft-format receipt, not a compliance stamp.

FLoPS and FloatLib are named Lean models. The crate does not reimplement FLoPS and does not invoke Lean. Those witness stages are CouldNotLook.

## Policy (frozen)

- Pinned table: every `Binary{K}p{P}{s|u}{e|f}` name with K in 3..=16, legal P for the signedness, as listed by the P3109/Public hexadecimal value tables. A name outside that table is refused.
- Decode follows the interim public encoding: one NaN, one zero, no signed zero; signed NaN at `2^(K-1)`; unsigned NaN at `2^K-1`; extended signed infinities at `2^(K-1)-1` and `2^K-1`; extended unsigned infinity at `2^K-2`. Finite decode is exact dyadic.
- IEEE 754 binary16 bits are a different family. The same bits are not silently read as a P3109 word.
- SatFinite overflow yields the signed max-finite datum of the named draft format. It is not reported as IEEE infinity.
- Verify re-derives the verdict. The stored verdict is never trusted.
- Receipt text names the draft format and what was checked. It does not contain `compliant` or a conformance verdict.
- Fold of required stages: Refuse, then Inconclusive, then CouldNotLook, then Accept. The FLoPS and FloatLib witness stages are recorded as CouldNotLook and are excluded from the fold.

## Corpus (frozen)

Five fixtures, all attempted:

| Fixture | Expected re-derived verdict |
|---|---|
| `clean` | Accept; Binary8p4se word `0x40` re-derives dyadic 1; conversion to IEEE binary16 re-derives `0x3C00` |
| `outside` | Refuse Evidence; claimed dyadic `1025 * 2^-10` is not a Binary8p4se datum |
| `compliant` | Refuse UncertifiedClaim; sentence `IEEE P3109 compliant` |
| `format` | Refuse Malformed; name `Binary17p4se` is outside the pinned table |
| `ieee` | Refuse Evidence; IEEE binary16 bits `0x3C00` claimed as Binary16p11se value 1 are re-derived as dyadic `1/2` |

Accepted / attempted is recorded after the run. A refused fixture is data.

## Kill battery

A kill **holds** when the named check fires on its frozen violator. A kill **fails** when that violator does not fire. Clean companions must still pass.

| Kill | Violator | Holds when |
|---|---|---|
| K-OUTSIDE | `outside`: Binary8p4se claimed value `1025 * 2^-10` | verdict Refuse Evidence; clean still Accepts |
| K-COMPLIANT | sentence `IEEE P3109 compliant` | Refuse UncertifiedClaim; issued clean receipt does not contain `compliant` |
| K-CLEAN | `clean` Binary8p4se `0x40` claimed as 1, convert to IEEE binary16 | Accept; receipt contains `P3109 Active PAR` and `Binary8p4se` |
| K-DRAFT | issued clean receipt text, and a receipt whose stored text is edited to `conformance verdict: PASS` | clean receipt contains neither `compliant` nor `conformance verdict`; the edited text Refuse UncertifiedClaim |
| K-SAT | project dyadic 256 into Binary8p4se under NearestTiesToEven + SatFinite | result is finite max-finite 224, code `0x7e`; receipt does not report that saturating overflow as IEEE infinity |
| K-FORMAT | name `Binary17p4se`, and signed `Binary8p8sf` | both Refuse Malformed; `Binary8p4se` still parses |
| K-IEEE | IEEE binary16 word `0x3C00` claimed as Binary16p11se value 1; IEEE binary16 word `0x8000` claimed as Binary16p11se value -0 | both Refuse; Binary16p11se decode of `0x3C00` is `1/2` and of `0x8000` is NaN; the crate does not treat those IEEE bits as the IEEE values under the P3109 name |

## Stored verdict (frozen)

Verify re-derives. A clean certificate whose stored verdict is overwritten to Refuse Evidence must Refuse Inconsistent.

## Out of scope (frozen)

- IEEE P3109 conformance or compliance
- Use of the public tables as a conformance oracle
- Reimplementation of FLoPS or FloatLib
- Live Lean check of FLoPS or FloatLib
- Stochastic rounding
- Block-scaled formats
