//! Pinned draft-format names from the interim public tables.

/// One named P3109-style descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    /// Public-table name, for example `Binary8p4se`.
    pub name: String,
    /// Bitwidth K.
    pub k: u32,
    /// Precision P, counting the leading bit.
    pub p: u32,
    /// True for a signed format.
    pub signed: bool,
    /// True for an extended domain.
    pub extended: bool,
}

impl Descriptor {
    /// Exponent field width.
    pub fn exp_width(&self) -> u32 {
        if self.signed {
            self.k - self.p
        } else {
            self.k - self.p + 1
        }
    }

    /// Exponent bias `2^(W-1)`.
    pub fn bias(&self) -> i32 {
        1i32 << (self.exp_width() - 1)
    }

    /// Trailing significand bits.
    pub fn trailing_bits(&self) -> u32 {
        self.p - 1
    }

    /// Number of stored codes.
    pub fn code_count(&self) -> u32 {
        1u32 << self.k
    }
}

/// Why a name is outside the pinned draft table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatError {
    /// The name does not match `Binary{K}p{P}{s|u}{e|f}`.
    BadName,
    /// K is outside the pinned public-table range 3..=16.
    Bitwidth,
    /// P is illegal for the named signedness, or outside 1..=K.
    Precision,
}

/// Parse a public-table name and refuse anything outside the pinned draft table.
pub fn parse_name(name: &str) -> Result<Descriptor, FormatError> {
    let rest = name.strip_prefix("Binary").ok_or(FormatError::BadName)?;
    let p_at = rest.find('p').ok_or(FormatError::BadName)?;
    let k: u32 = rest[..p_at].parse().map_err(|_| FormatError::BadName)?;
    let tail = &rest[p_at + 1..];
    if tail.len() < 3 {
        return Err(FormatError::BadName);
    }
    let suffix = &tail[tail.len() - 2..];
    let p: u32 = tail[..tail.len() - 2]
        .parse()
        .map_err(|_| FormatError::BadName)?;
    let (signed, extended) = match suffix {
        "se" => (true, true),
        "sf" => (true, false),
        "ue" => (false, true),
        "uf" => (false, false),
        _ => return Err(FormatError::BadName),
    };
    if !(3..=16).contains(&k) {
        return Err(FormatError::Bitwidth);
    }
    if p == 0 || p > k {
        return Err(FormatError::Precision);
    }
    if signed && p >= k {
        return Err(FormatError::Precision);
    }
    if !signed && p > k {
        return Err(FormatError::Precision);
    }
    Ok(Descriptor {
        name: name.to_string(),
        k,
        p,
        signed,
        extended,
    })
}

/// Count of names in the pinned draft table.
pub fn pinned_table_len() -> usize {
    let mut n = 0usize;
    for k in 3..=16 {
        // signed P = 1..k-1, two domains
        n += ((k - 1) * 2) as usize;
        // unsigned P = 1..k, two domains
        n += (k * 2) as usize;
    }
    n
}
