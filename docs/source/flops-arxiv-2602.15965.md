# FLoPS arXiv abstract excerpt

- Fetch date: 2027-01-01 UTC
- URL: https://arxiv.org/abs/2602.15965
- Version line on the fetched page: arXiv:2602.15965v3 [cs.MS] 17 May 2026
- Label: [verified-by-fetch]
- Authors named on the page: Tung-Che Chang, Sehyeok Park, Jay P. Lim, Santosh Nagarakatte

## Abstract excerpt

The upcoming IEEE-P3109 standard for low-precision floating-point arithmetic can become the foundation of future machine learning hardware and software. Unlike IEEE-754, P3109 introduces a parametric framework defined by bitwidth, precision, signedness, and domain. This flexibility results in a vast combinatorial space of formats — some with as little as one bit of precision — alongside novel features such as stochastic rounding and saturation arithmetic. These deviations create a unique verification gap that this paper intends to address.

This paper presents FLoPS, Formalization in Lean of the P3109 Standard, which is a formal model of P3109 in Lean.

## Encoding facts used by this crate

The fetched HTML text of the paper states:

- A P3109 format is a tuple of bitwidth K, precision P, signedness, and domain.
- K is at least 3. P is at least 1. Signed formats require P < K. Unsigned formats require P ≤ K.
- Signed bias is `2^(K-P-1)`. Unsigned bias is `2^(K-P)`.
- Special-value encodings named in the paper's Table 1:
  - Signed extended / signed finite NaN: `2^(K-1)`
  - Unsigned extended / unsigned finite NaN: `2^K-1`
  - Signed extended +∞: `2^(K-1)-1`
  - Signed extended −∞: `2^K-1`
  - Unsigned extended +∞: `2^K-2`
- Signed P3109 formats do not support signed zeroes. The IEEE 754 −0 encoding is used for NaN.
- Saturation modes named in the paper: SatFinite, SatInf, SatPropagate.

These encoding facts were checked against P3109/Public hexadecimal value tables for Binary8p4se, Binary8p4sf, Binary8p4ue, Binary8p4uf, Binary8p3se, Binary8p1se, Binary8p1uf, Binary8p8uf, Binary4p2sf, Binary3p1se, Binary3p1sf, and Binary16p11se. That check is interim-table agreement. It is not a conformance result.

## Authors' claims, not re-run

The abstract says FastTwoSum computes exact overflow error under saturation, and that ExtractScalar properties fail for one-bit-precision formats. Those sentences are the authors' claims. This crate did not rebuild FLoPS.

## Witness status

FLoPS is a named Lean model. This crate does not reimplement FLoPS. The FLoPS witness stage is CouldNotLook.
