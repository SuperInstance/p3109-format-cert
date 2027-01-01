# FloatLib P3109 chapter excerpt

- Fetch date: 2027-01-01 UTC
- URL: https://lean-dojo.github.io/FloatLib/#/chapter/low-precision-formats-for-machine-learning/the-ieee-p3109-interim-report
- Label: [verified-by-fetch]
- Chapter heading on the fetched page: The IEEE P3109 interim report

## Excerpt

The fetched chapter says it follows version 4.1 of the IEEE Working Group P3109 Interim Report on Arithmetic Formats for Machine Learning, dated 14 September 2026. It says that report is a working-group draft and hasn't been approved as an IEEE standard.

A P3109 format has four knobs: total width, precision (the number of significant bits), signedness, and domain, finite without infinities or extended with them.

The required instances named on the page are Binary8p4se, Binary8p3se, Binary4p2sf, and Binary8p1uf for block scales.

`binary8p4se` is Section 3.2's shorthand for eight bits, precision four, signed, extended. The page's `#eval` lines report:

- binary8p4se exponentBits, trailingBits, exponentBias = (4, 3, 8)
- binary8p4se nanBits, positiveInfinityBits, negativeInfinityBits = (128, 127, 255)
- decode 0x01 = finite significand 1, exponent -10
- decode 0x08 = finite significand 8, exponent -10
- decode 0x7e = finite significand 14, exponent 4

The page says conversion from an exact number to a code is projection: round to precision, apply the saturation rule, encode. It names saturation modes finite, propagate, and none. It says the report names no default, and that Section 4.5 requires minimum operation specializations under (NearestTiesToEven, SatNone).

## What this crate takes from the excerpt

Descriptor names, bias, special codes, and the three decoded Binary8p4se examples. The Lean chapter was not executed here. Agreement with those printed examples is a local decode check, not a FloatLib proof replay.
