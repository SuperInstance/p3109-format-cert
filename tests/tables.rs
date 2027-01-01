//! Interim-table agreement. Not a conformance check.

use p3109_format_cert::{decode, parse_name, Datum};
use std::fs;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn parse_hexfloat(text: &str) -> Result<Datum, String> {
    let s = text.trim();
    match s {
        "NaN" => return Ok(Datum::Nan),
        "Inf" => return Ok(Datum::Inf),
        "-Inf" => return Ok(Datum::NegInf),
        _ => {}
    }
    let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else {
        (false, s)
    };
    let body = body
        .strip_prefix("0x")
        .ok_or_else(|| format!("bad hexfloat {text}"))?;
    let (mant, exp) = body
        .split_once('p')
        .ok_or_else(|| format!("bad hexfloat {text}"))?;
    let exp: i32 = exp.parse().map_err(|_| format!("bad exp {text}"))?;
    let (ip, fp) = match mant.split_once('.') {
        Some((a, b)) => (a, b),
        None => (mant, ""),
    };
    let digits = format!("{ip}{fp}");
    let mut num = if digits.is_empty() {
        0i128
    } else {
        i128::from_str_radix(&digits, 16).map_err(|_| format!("bad mant {text}"))?
    };
    let mut e = exp - 4 * (fp.len() as i32);
    if num == 0 {
        return Ok(Datum::Finite(dyadic_exact::Dyadic::ZERO));
    }
    while num % 2 == 0 {
        num /= 2;
        e += 1;
    }
    if neg {
        num = -num;
    }
    let d = dyadic_exact::Dyadic::new(num, e).map_err(|err| err.to_string())?;
    Ok(Datum::Finite(d))
}

fn check_table(file: &str, format: &str) -> (usize, usize) {
    let desc = parse_name(format).expect(format);
    let text = fs::read_to_string(data(file)).expect(file);
    let mut rows = 0usize;
    let mut matched = 0usize;
    for (i, line) in text.lines().enumerate() {
        if i == 0 {
            continue;
        }
        let mut cols = line.split(',');
        let code = cols.next().expect("code");
        let value = cols.next().expect("value");
        let word = u32::from_str_radix(code.trim_start_matches("0x"), 16).expect(code);
        let want = parse_hexfloat(value).expect(value);
        let got = decode(&desc, word).expect("decode");
        rows += 1;
        if got == want {
            matched += 1;
        }
    }
    (matched, rows)
}

#[test]
fn interim_tables_agree_with_decode() {
    let tables = [
        ("Binary8p4se.csv", "Binary8p4se"),
        ("Binary3p1se.csv", "Binary3p1se"),
        ("Binary8p1uf.csv", "Binary8p1uf"),
        ("Binary4p2sf.csv", "Binary4p2sf"),
        ("Binary8p8uf.csv", "Binary8p8uf"),
    ];
    let mut matched = 0usize;
    let mut rows = 0usize;
    for (file, format) in tables {
        let (m, r) = check_table(file, format);
        assert_eq!(m, r, "{format} interim-table agreement {m}/{r}");
        matched += m;
        rows += r;
    }
    assert_eq!(matched, rows);
    assert!(rows > 0);
}
