// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact rationals over `i128`.
//!
//! Every operation is checked: if the result does not fit, [`Error::Overflow`] is returned instead
//! of an incorrect value. A `Q` value is always reduced and with a positive denominator, so
//! structural equality is mathematical equality.

// `add`, `mul`, `neg`… return a `Result` (they can overflow), so the `std::ops` traits, whose
// signature admits no failure, are not implemented.
#![allow(clippy::should_implement_trait)]

use std::fmt;

/// Reason why an evaluation produces no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Division by zero (includes `0^k` with `k < 0`).
    DivZero,
    /// Argument outside the domain: factorial of a negative number, non-integer exponent…
    Domain,
    /// The result does not fit in `i128`, or the budget of steps ran out.
    /// It is a limit of the implementation, not a mathematical fact.
    Overflow,
    /// Variable with no value assigned.
    Unbound,
}

impl Error {
    /// `true` if the error is mathematical (not a resource limit).
    pub fn is_math(self) -> bool {
        self != Error::Overflow
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::DivZero => "division by zero",
            Error::Domain => "outside the domain",
            Error::Overflow => "overflow (limit of i128 or of steps)",
            Error::Unbound => "unbound variable",
        })
    }
}

pub type R<T> = Result<T, Error>;

/// Reduced rational `n/d`, with `d > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Q {
    n: i128,
    d: i128,
}

/// GCD without divisions: if both fit in 64 bits (the usual case), the ASM kernel `bf_gcd_u64`;
/// otherwise Stein's binary algorithm on 128 bits. A `u128 % u128` division is a call to
/// `__umodti3` of tens of cycles; the binary algorithm only subtracts and shifts.
pub(crate) fn gcd(mut a: u128, mut b: u128) -> u128 {
    if a == 1 || b == 1 {
        return 1;
    }
    if a <= u64::MAX as u128 && b <= u64::MAX as u128 {
        return crate::arch::gcd_u64(a as u64, b as u64) as u128;
    }
    // one in 64 bits and the other not (large numerator, small denominator): one Euclid step
    // leaves both in 64 bits, without the ~128 rounds of the binary algorithm
    if b != 0 && b <= u64::MAX as u128 {
        return crate::arch::gcd_u64(b as u64, (a % b) as u64) as u128;
    }
    if a != 0 && a <= u64::MAX as u128 {
        return crate::arch::gcd_u64(a as u64, (b % a) as u64) as u128;
    }
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let k = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            return a << k;
        }
        if a <= u64::MAX as u128 && b <= u64::MAX as u128 {
            return (crate::arch::gcd_u64(a as u64, b as u64) as u128) << k;
        }
    }
}

const OV: Error = Error::Overflow;

impl Q {
    pub const ZERO: Q = Q { n: 0, d: 1 };
    pub const ONE: Q = Q { n: 1, d: 1 };

    pub fn int(n: i128) -> Q {
        Q { n, d: 1 }
    }

    pub fn new(n: i128, d: i128) -> R<Q> {
        if d == 1 {
            return Ok(Q { n, d: 1 });
        }
        if d == 0 {
            return Err(Error::DivZero);
        }
        let (mut n, mut d) = (n, d);
        if d < 0 {
            n = n.checked_neg().ok_or(OV)?;
            d = d.checked_neg().ok_or(OV)?;
        }
        // g <= d <= i128::MAX, so it fits in i128.
        let g = gcd(n.unsigned_abs(), d as u128) as i128;
        if g > 1 {
            n /= g;
            d /= g;
        }
        Ok(Q { n, d })
    }

    pub fn num(self) -> i128 {
        self.n
    }
    pub fn den(self) -> i128 {
        self.d
    }
    pub fn is_int(self) -> bool {
        self.d == 1
    }
    pub fn to_int(self) -> Option<i128> {
        self.is_int().then_some(self.n)
    }

    pub fn neg(self) -> R<Q> {
        Ok(Q {
            n: self.n.checked_neg().ok_or(OV)?,
            d: self.d,
        })
    }

    pub fn add(self, o: Q) -> R<Q> {
        if self.d == 1 && o.d == 1 {
            return Ok(Q::int(self.n.checked_add(o.n).ok_or(OV)?));
        }
        let g = gcd(self.d as u128, o.d as u128) as i128;
        let (a, b) = (self.d / g, o.d / g);
        let n = self
            .n
            .checked_mul(b)
            .and_then(|x| o.n.checked_mul(a).and_then(|y| x.checked_add(y)))
            .ok_or(OV)?;
        let d = self.d.checked_mul(b).ok_or(OV)?;
        Q::new(n, d)
    }

    pub fn sub(self, o: Q) -> R<Q> {
        self.add(o.neg()?)
    }

    pub fn mul(self, o: Q) -> R<Q> {
        if self.d == 1 && o.d == 1 {
            return Ok(Q::int(self.n.checked_mul(o.n).ok_or(OV)?));
        }
        // Cross reduction before multiplying, to delay overflow.
        let g1 = gcd(self.n.unsigned_abs(), o.d as u128) as i128;
        let g2 = gcd(o.n.unsigned_abs(), self.d as u128) as i128;
        let n = (self.n / g1).checked_mul(o.n / g2).ok_or(OV)?;
        let d = (self.d / g2).checked_mul(o.d / g1).ok_or(OV)?;
        Q::new(n, d)
    }

    pub fn recip(self) -> R<Q> {
        Q::new(self.d, self.n)
    }

    pub fn div(self, o: Q) -> R<Q> {
        self.mul(o.recip()?)
    }

    /// Integer power. Convention: `0^0 = 1`; `0^k` with `k < 0` is division by zero.
    pub fn pow(self, e: i128) -> R<Q> {
        if e < 0 {
            return self.recip()?.pow(e.checked_neg().ok_or(OV)?);
        }
        if self.n == 0 {
            return Ok(if e == 0 { Q::ONE } else { Q::ZERO });
        }
        if self.d == 1 && self.n == 1 {
            return Ok(Q::ONE);
        }
        if self.d == 1 && self.n == -1 {
            return Ok(if e % 2 == 0 { Q::ONE } else { self });
        }
        let (mut base, mut e, mut acc) = (self, e as u128, Q::ONE);
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(base)?;
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(base)?;
            }
        }
        Ok(acc)
    }
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}
