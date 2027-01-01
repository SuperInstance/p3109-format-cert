//! Round a dyadic to the named draft format, then apply saturation.

use dyadic_exact::Dyadic;

use crate::decode::{decode, max_finite, Datum, DecodeError};
use crate::format::Descriptor;

/// Named rounding mode recorded on the receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Round to nearest, ties to even.
    NearestTiesToEven,
    /// Round to nearest, ties away from zero.
    NearestTiesToAway,
    /// Round toward zero.
    TowardZero,
    /// Round toward +∞.
    TowardPositive,
    /// Round toward −∞.
    TowardNegative,
}

impl Rounding {
    /// Parse a frozen mode name.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "NearestTiesToEven" => Self::NearestTiesToEven,
            "NearestTiesToAway" => Self::NearestTiesToAway,
            "TowardZero" => Self::TowardZero,
            "TowardPositive" => Self::TowardPositive,
            "TowardNegative" => Self::TowardNegative,
            _ => return None,
        })
    }

    /// Receipt spelling.
    pub fn name(self) -> &'static str {
        match self {
            Self::NearestTiesToEven => "NearestTiesToEven",
            Self::NearestTiesToAway => "NearestTiesToAway",
            Self::TowardZero => "TowardZero",
            Self::TowardPositive => "TowardPositive",
            Self::TowardNegative => "TowardNegative",
        }
    }
}

/// Named saturation mode recorded on the receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saturation {
    /// Clamp overflow to the max-finite datum.
    SatFinite,
    /// Overflow to infinity when the domain is extended, otherwise NaN.
    SatNone,
    /// Preserve infinities; finite overflow saturates like SatFinite.
    SatPropagate,
}

impl Saturation {
    /// Parse a frozen mode name.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "SatFinite" => Self::SatFinite,
            "SatNone" => Self::SatNone,
            "SatPropagate" => Self::SatPropagate,
            _ => return None,
        })
    }

    /// Receipt spelling.
    pub fn name(self) -> &'static str {
        match self {
            Self::SatFinite => "SatFinite",
            Self::SatNone => "SatNone",
            Self::SatPropagate => "SatPropagate",
        }
    }
}

/// Result of projection, including the encoded word when one exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projected {
    /// Projected datum.
    pub datum: Datum,
    /// Encoded word, when the datum has a code in this format.
    pub word: Option<u32>,
    /// True when the finite input overflowed the max-finite magnitude.
    pub overflowed: bool,
    /// True when SatFinite or SatPropagate clamped a finite overflow.
    pub saturated: bool,
}

fn leading_exp(value: &Dyadic) -> i32 {
    let mant = value.mantissa().unsigned_abs();
    let bits = 128 - mant.leading_zeros();
    (bits as i32 - 1) + value.exponent()
}

fn round_to_grid(
    value: &Dyadic,
    quantum_exp: i32,
    rounding: Rounding,
) -> Result<Dyadic, DecodeError> {
    if value.is_zero() {
        return Ok(Dyadic::ZERO);
    }
    let mant = value.mantissa();
    let exp = value.exponent();
    let shift = quantum_exp - exp;
    if shift <= 0 {
        return Ok(*value);
    }
    if shift >= 127 {
        let away = match rounding {
            Rounding::TowardZero => false,
            Rounding::TowardPositive => mant > 0,
            Rounding::TowardNegative => mant < 0,
            Rounding::NearestTiesToEven | Rounding::NearestTiesToAway => false,
        };
        if !away {
            return Ok(Dyadic::ZERO);
        }
        let unit = Dyadic::new(1, quantum_exp).map_err(|_| DecodeError::Overflow)?;
        return Ok(if mant < 0 { unit.neg() } else { unit });
    }
    let neg = mant < 0;
    let mag = mant.unsigned_abs();
    let q = mag >> shift;
    let mask = (1u128 << shift) - 1;
    let rem = mag & mask;
    let half = 1u128 << (shift - 1);
    let mut rounded = q;
    let inexact = rem != 0;
    if inexact {
        let bump = match rounding {
            Rounding::TowardZero => false,
            Rounding::TowardPositive => !neg,
            Rounding::TowardNegative => neg,
            Rounding::NearestTiesToAway => rem >= half,
            Rounding::NearestTiesToEven => rem > half || (rem == half && (q & 1) == 1),
        };
        if bump {
            rounded += 1;
        }
    }
    let signed = if neg {
        -(rounded as i128)
    } else {
        rounded as i128
    };
    Dyadic::new(signed, quantum_exp).map_err(|_| DecodeError::Overflow)
}

fn round_to_precision(
    desc: &Descriptor,
    value: &Dyadic,
    rounding: Rounding,
) -> Result<Dyadic, DecodeError> {
    if value.is_zero() {
        return Ok(Dyadic::ZERO);
    }
    if !desc.signed && value.sign() < 0 {
        return Err(DecodeError::WordWidth);
    }
    let emin = 1 - desc.bias();
    let lead = leading_exp(value);
    let quantum = if lead < emin {
        emin - (desc.p as i32 - 1)
    } else {
        lead - (desc.p as i32 - 1)
    };
    let rounded = round_to_grid(value, quantum, rounding)?;
    if rounded.is_zero() {
        return Ok(rounded);
    }
    let new_lead = leading_exp(&rounded);
    if new_lead != lead && new_lead >= emin {
        let quantum2 = new_lead - (desc.p as i32 - 1);
        return round_to_grid(&rounded, quantum2, rounding);
    }
    Ok(rounded)
}

fn encode_datum(desc: &Descriptor, datum: Datum) -> Option<u32> {
    (0..desc.code_count()).find(|&word| decode(desc, word).ok() == Some(datum))
}

/// Project a finite dyadic into the named draft format.
pub fn project(
    desc: &Descriptor,
    value: &Dyadic,
    rounding: Rounding,
    saturation: Saturation,
) -> Result<Projected, DecodeError> {
    let rounded = round_to_precision(desc, value, rounding)?;
    let max = max_finite(desc)?;
    let overflowed = rounded.abs_cmp_max(&max);
    if !overflowed {
        let datum = Datum::Finite(rounded);
        return Ok(Projected {
            word: encode_datum(desc, datum),
            datum,
            overflowed: false,
            saturated: false,
        });
    }
    let negative = rounded.sign() < 0;
    match saturation {
        Saturation::SatFinite | Saturation::SatPropagate => {
            let mag = if negative { max.neg() } else { max };
            let datum = Datum::Finite(mag);
            Ok(Projected {
                word: encode_datum(desc, datum),
                datum,
                overflowed: true,
                saturated: true,
            })
        }
        Saturation::SatNone => {
            let datum = if desc.extended {
                if negative {
                    Datum::NegInf
                } else {
                    Datum::Inf
                }
            } else {
                Datum::Nan
            };
            Ok(Projected {
                word: encode_datum(desc, datum),
                datum,
                overflowed: true,
                saturated: false,
            })
        }
    }
}

trait AbsCmp {
    fn abs_cmp_max(&self, max: &Dyadic) -> bool;
}

impl AbsCmp for Dyadic {
    fn abs_cmp_max(&self, max: &Dyadic) -> bool {
        let mag = if self.sign() < 0 { self.neg() } else { *self };
        mag > *max
    }
}
