# Sources

Fetched 2027-01-01 UTC. Labels follow the nightshift convention.

| File | Source | Label |
|---|---|---|
| `ieee-p3109-par-2027-01-01.md` | https://standards.ieee.org/ieee/3109/11165/ | [verified-by-fetch] Active PAR |
| `p3109-public-README.md` | https://raw.githubusercontent.com/P3109/Public/main/README.md | [verified-by-fetch] unapproved drafts; must not be used for conformance/compliance |
| `p3109-hexadecimal-README.md` | https://raw.githubusercontent.com/P3109/Public/main/Value%20Tables/Hexadecimal/README.md | [verified-by-fetch] BinaryKpP names, K=3..16 |
| `flops-arxiv-2602.15965.md` | https://arxiv.org/abs/2602.15965 | [verified-by-fetch] FLoPS Lean model |
| `flops-README.md` | https://raw.githubusercontent.com/rutgers-apl/FLoPS/main/README.md | [verified-by-fetch] |
| `floatlib-README.md` | https://raw.githubusercontent.com/lean-dojo/FloatLib/main/README.md | [verified-by-fetch] P3109 operations; is754version2019 false |
| `floatlib-p3109-chapter-2027-01-01.md` | FloatLib P3109 interim-report chapter | [verified-by-fetch] |

Interim public value tables used as decode oracles live under `tests/data/`. The P3109/Public README says those tables must not be used for conformance or compliance. Agreement with a table row is a draft-format decode check.

The IEEE P3109 Interim Report PDF was downloaded from P3109/Public on the same day. Text extraction of that PDF was not available on this machine, so the PDF is not copied into this tree. Descriptor rules used here were taken from the fetched FLoPS paper text, FLoPS Defs.lean, FloatLib chapter evals, and the hexadecimal tables.

P3109/D1 catalog dates are [search-extract] only and are not treated as confirmed.
