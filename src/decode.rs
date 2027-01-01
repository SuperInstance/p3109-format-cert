//! Exact decode of a draft-format word into a dyadic datum.

use dyadic_exact::Dyadic;

use crate::format::Descriptor;

/// A decoded draft-format datum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Datum {
    /// Exact finite dyadic.
    Finite(Dyadic),
    /// The format's single NaN.
    Nan,
    /// Positive infinity, extended domain only.
    Inf,
    /// Negative infinity, signed extended domain only.
    NegInf,
}

impl Datum {
    /// Canonical text used in receipts and bitwise digests.
    pub fn canonical(&self) -> String {
        match self {
            Self::Finite(d) => format!("finite:{}*2^{}", d.mantissa(), d.exponent()),
            Self::Nan => "nan".to_string(),
            Self::Inf => "inf".to_string(),
            Self::NegInf => "-inf".to_string(),
        }
    }
}

/// Why a word cannot be decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The word does not fit in K bits.
    WordWidth,
    /// Exact construction overflowed the dyadic significand.
    Overflow,
}

fn finite_from_code(desc: &Descriptor, code: u32) -> Result<Dyadic, DecodeError> {
    let trailing = desc.trailing_bits();
    let trail_mask = if trailing == 0 {
        0
    } else {
        (1u32 << trailing) - 1
    };
    let trail = code & trail_mask;
    let exp_field = code >> trailing;
    let bias = desc.bias();
    let (mant, exp) = if exp_field == 0 {
        // subnormal: trail * 2^(1 - bias - (P-1))
        (i128::from(trail), 1 - bias - (desc.p as i32 - 1))
    } else {
        let hidden = if trailing == 0 {
            1i128
        } else {
            1i128 << trailing
        };
        let mant = hidden + i128::from(trail);
        let unbiased = exp_field as i32 - bias;
        (mant, unbiased - (desc.p as i32 - 1))
    };
    Dyadic::new(mant, exp).map_err(|_| DecodeError::Overflow)
}

/// Decode one K-bit word under the named draft format.
pub fn decode(desc: &Descriptor, word: u32) -> Result<Datum, DecodeError> {
    if word >= desc.code_count() {
        return Err(DecodeError::WordWidth);
    }
    let k = desc.k;
    if desc.signed && word == (1u32 << (k - 1)) {
        return Ok(Datum::Nan);
    }
    if !desc.signed && word == desc.code_count() - 1 {
        return Ok(Datum::Nan);
    }
    if desc.extended && desc.signed && word == (1u32 << (k - 1)) - 1 {
        return Ok(Datum::Inf);
    }
    if desc.extended && desc.signed && word == desc.code_count() - 1 {
        return Ok(Datum::NegInf);
    }
    if desc.extended && !desc.signed && word == desc.code_count() - 2 {
        return Ok(Datum::Inf);
    }

    let mut code = word;
    let mut negative = false;
    if desc.signed && word > (1u32 << (k - 1)) {
        negative = true;
        code = word - (1u32 << (k - 1));
    }
    let mag = finite_from_code(desc, code)?;
    if negative {
        Ok(Datum::Finite(mag.neg()))
    } else {
        Ok(Datum::Finite(mag))
    }
}

/// Positive max-finite code of the named draft format.
pub fn max_finite_code(desc: &Descriptor) -> u32 {
    if desc.signed && desc.extended {
        (1u32 << (desc.k - 1)) - 2
    } else if desc.signed {
        (1u32 << (desc.k - 1)) - 1
    } else if desc.extended {
        desc.code_count() - 3
    } else {
        desc.code_count() - 2
    }
}

/// Positive max-finite value.
pub fn max_finite(desc: &Descriptor) -> Result<Dyadic, DecodeError> {
    match decode(desc, max_finite_code(desc))? {
        Datum::Finite(d) => Ok(d),
        _ => Err(DecodeError::Overflow),
    }
}

/// Encode an exact finite dyadic, or `None` when it is not a datum of the format.
pub fn encode_finite(desc: &Descriptor, value: &Dyadic) -> Option<u32> {
    for word in 0..desc.code_count() {
        if let Ok(Datum::Finite(d)) = decode(desc, word) {
            if d == *value {
                return Some(word);
            }
        }
    }
    None
}

/// True when `value` is exactly a finite datum of the named format.
pub fn fits_finite(desc: &Descriptor, value: &Dyadic) -> bool {
    encode_finite(desc, value).is_some()
}
