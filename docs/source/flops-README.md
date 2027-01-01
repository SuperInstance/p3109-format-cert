# FLoPS repository README excerpt

- Fetch date: 2027-01-01 UTC
- URL: https://raw.githubusercontent.com/rutgers-apl/FLoPS/main/README.md
- Label: [verified-by-fetch]

## Excerpt

Semantics, Operations, and Properties of P3109 Floating-Point Representations in Lean

The FLoPS framework formalizes the upcoming IEEE P3109 standard in Lean.

The upcoming IEEE-P3109 standard for low-precision floating-point arithmetic can become the foundation of future machine learning hardware and software. Unlike the fixed types of IEEE-754, P3109 introduces a parametric framework defined by bitwidth, precision, signedness, and domain.

The directory Flops/P3109 is the formalization of the P3109 standard. Defs.lean contains the P3109 algebraic data type.

## Defs.lean fields fetched the same day

- URL: https://raw.githubusercontent.com/rutgers-apl/FLoPS/main/Flops/P3109/Defs.lean
- `Signedness`: signed | unsigned
- `Domain`: finite | extended
- `p3109_format` fields: K, P, signedness, domain
- `W`: signed `K - P`; unsigned `K - P + 1`
- `bias`: `2^(W-1)`

## Bijection.lean decode fetched the same day

- URL: https://raw.githubusercontent.com/rutgers-apl/FLoPS/main/Flops/P3109/Bijection.lean
- `n_to_p3109` maps NaN and infinity codes as in the paper table, then decodes finite codes from trailing bits and biased exponent.

This crate's decoder was written from those fetched rules and checked against interim public tables. The Lean development was not compiled here.
