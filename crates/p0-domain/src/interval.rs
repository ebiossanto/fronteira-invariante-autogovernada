#![forbid(unsafe_code)]
//! Aritmética intervalar com arredondamento externo.
//!
//! O tipo [`Interval`] representa um intervalo fechado `[lower, upper]` e
//! todas as operações usam **arredondamento externo**: o limite inferior é
//! arredondado para baixo ([`f64::next_down`]) e o limite superior para cima
//! ([`f64::next_up`]). Isso garante que o resultado matemático exato de cada
//! operação esteja sempre contido no intervalo resultante — propriedade
//! essencial para a superaproximação conservadora do P0.
//!
//! # Limitação
//!
//! Overflow para infinito não é tratado (os valores do P0 são pequenos:
//! posições em metros, velocidades em m/s). Se uma operação produzir
//! infinito, o intervalo resultante será inválido e deve ser detectado
//! pelo chamador.

use serde::{Deserialize, Deserializer, Serialize};

/// Intervalo fechado `[lower, upper]` com arredondamento externo.
///
/// Invariante: `lower <= upper` e ambos são finitos.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Interval {
    lower: f64,
    upper: f64,
}

impl Interval {
    /// Constrói um intervalo validado. `lower <= upper`, ambos finitos.
    pub fn new(lower: f64, upper: f64) -> Result<Self, crate::DomainError> {
        if !lower.is_finite() || !upper.is_finite() {
            return Err(crate::DomainError::NonFinite("Interval"));
        }
        if lower > upper {
            return Err(crate::DomainError::InvalidInterval { lower, upper });
        }
        Ok(Self { lower, upper })
    }

    /// Intervalo ponto `[v, v]`.
    pub fn point(v: f64) -> Result<Self, crate::DomainError> {
        Self::new(v, v)
    }

    pub fn lower(&self) -> f64 {
        self.lower
    }

    pub fn upper(&self) -> f64 {
        self.upper
    }

    /// Largura do intervalo (`upper - lower`).
    pub fn width(&self) -> f64 {
        self.upper - self.lower
    }

    /// Verifica se `v` está contido no intervalo.
    pub fn contains(&self, v: f64) -> bool {
        v >= self.lower && v <= self.upper
    }

    /// `true` se todo o intervalo é não negativo (`lower >= 0`).
    pub fn is_non_negative(&self) -> bool {
        self.lower >= 0.0
    }

    /// `true` se todo o intervalo é não positivo (`upper <= 0`).
    pub fn is_non_positive(&self) -> bool {
        self.upper <= 0.0
    }

    /// Soma intervalar com arredondamento externo.
    ///
    /// `[a, b] + [c, d] = [a+c, b+d]` com `a+c` arredondado para baixo e
    /// `b+d` arredondado para cima.
    pub fn add_interval(self, other: Self) -> Self {
        Self {
            lower: (self.lower + other.lower).next_down(),
            upper: (self.upper + other.upper).next_up(),
        }
    }

    /// Subtração intervalar com arredondamento externo.
    ///
    /// `[a, b] - [c, d] = [a-d, b-c]` com arredondamento externo.
    pub fn sub_interval(self, other: Self) -> Self {
        Self {
            lower: (self.lower - other.upper).next_down(),
            upper: (self.upper - other.lower).next_up(),
        }
    }

    /// Multiplicação intervalar com arredondamento externo.
    ///
    /// `[a, b] * [c, d] = [min(ac, ad, bc, bd), max(ac, ad, bc, bd)]` com
    /// arredondamento externo.
    pub fn mul_interval(self, other: Self) -> Self {
        let products = [
            self.lower * other.lower,
            self.lower * other.upper,
            self.upper * other.lower,
            self.upper * other.upper,
        ];
        let min = products.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = products.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        Self {
            lower: min.next_down(),
            upper: max.next_up(),
        }
    }

    /// Multiplicação por escalar com arredondamento externo.
    ///
    /// `k * [a, b] = [k*a, k*b]` se `k >= 0`, `[k*b, k*a]` se `k < 0`.
    pub fn mul_scalar(self, k: f64) -> Self {
        if k >= 0.0 {
            Self {
                lower: (k * self.lower).next_down(),
                upper: (k * self.upper).next_up(),
            }
        } else {
            Self {
                lower: (k * self.upper).next_down(),
                upper: (k * self.lower).next_up(),
            }
        }
    }

    /// `max(0, self)` com arredondamento externo.
    ///
    /// O resultado é `[max(0, lower), max(0, upper)]`. Se o intervalo está
    /// inteiramente abaixo de zero, o resultado é `[0, 0]`.
    pub fn max_zero(self) -> Self {
        Self {
            lower: self.lower.max(0.0),
            upper: self.upper.max(0.0),
        }
    }

    /// `min(self, other)` com arredondamento externo.
    pub fn min(self, other: Self) -> Self {
        Self {
            lower: self.lower.min(other.lower).next_down(),
            upper: self.upper.min(other.upper).next_up(),
        }
    }

    /// `max(self, other)` com arredondamento externo.
    pub fn max(self, other: Self) -> Self {
        Self {
            lower: self.lower.max(other.lower).next_down(),
            upper: self.upper.max(other.upper).next_up(),
        }
    }
}

impl<'de> Deserialize<'de> for Interval {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Raw {
            lower: f64,
            upper: f64,
        }
        let r = Raw::deserialize(deserializer)?;
        Interval::new(r.lower, r.upper).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_validates_order_and_finitude() {
        assert!(Interval::new(1.0, 2.0).is_ok());
        assert!(Interval::new(2.0, 1.0).is_err());
        assert!(Interval::new(f64::NAN, 1.0).is_err());
        assert!(Interval::new(1.0, f64::INFINITY).is_err());
    }

    #[test]
    fn point_creates_degenerate_interval() {
        let i = Interval::point(5.0).unwrap();
        assert_eq!(i.lower(), 5.0);
        assert_eq!(i.upper(), 5.0);
        assert_eq!(i.width(), 0.0);
    }

    #[test]
    fn add_uses_outward_rounding() {
        let a = Interval::new(1.0, 2.0).unwrap();
        let b = Interval::new(3.0, 4.0).unwrap();
        let c = a.add_interval(b);
        // O arredondamento externo pode produzir valores levemente
        // conservadores (ex: next_down(4.0) < 4.0). O importante é que
        // o intervalo contenha o resultado exato.
        assert!(c.lower() <= 4.0);
        assert!(c.upper() >= 6.0);
        assert!(c.contains(4.0));
        assert!(c.contains(6.0));
    }

    #[test]
    fn sub_uses_outward_rounding() {
        let a = Interval::new(5.0, 6.0).unwrap();
        let b = Interval::new(1.0, 2.0).unwrap();
        let c = a.sub_interval(b);
        assert!(c.lower() <= 3.0);
        assert!(c.upper() >= 5.0);
        assert!(c.contains(3.0));
        assert!(c.contains(5.0));
    }

    #[test]
    fn mul_handles_sign_combinations() {
        // [-1, 2] * [3, 4] = [-4, 8]
        let a = Interval::new(-1.0, 2.0).unwrap();
        let b = Interval::new(3.0, 4.0).unwrap();
        let c = a.mul_interval(b);
        assert!(c.lower() <= -4.0);
        assert!(c.upper() >= 8.0);
        assert!(c.contains(-4.0));
        assert!(c.contains(8.0));

        // [-2, -1] * [3, 4] = [-8, -3]
        let a = Interval::new(-2.0, -1.0).unwrap();
        let c = a.mul_interval(b);
        assert!(c.lower() <= -8.0);
        assert!(c.upper() >= -3.0);
        assert!(c.contains(-8.0));
        assert!(c.contains(-3.0));
    }

    #[test]
    fn mul_scalar_negative_swaps_bounds() {
        let a = Interval::new(1.0, 2.0).unwrap();
        let c = a.mul_scalar(-3.0);
        assert!(c.lower() <= -6.0);
        assert!(c.upper() >= -3.0);
        assert!(c.contains(-6.0));
        assert!(c.contains(-3.0));
    }

    #[test]
    fn max_zero_clamps_negative_lower() {
        let a = Interval::new(-1.0, 2.0).unwrap();
        let c = a.max_zero();
        assert_eq!(c.lower(), 0.0);
        assert_eq!(c.upper(), 2.0);

        let b = Interval::new(-3.0, -1.0).unwrap();
        let c = b.max_zero();
        assert_eq!(c.lower(), 0.0);
        assert_eq!(c.upper(), 0.0);
    }

    #[test]
    fn min_and_max_are_elementwise() {
        let a = Interval::new(1.0, 5.0).unwrap();
        let b = Interval::new(3.0, 4.0).unwrap();
        // O arredondamento externo pode produzir valores levemente
        // conservadores. O importante é que o intervalo contenha o resultado.
        let min = a.min(b);
        assert!(min.lower() <= 1.0);
        assert!(min.upper() >= 4.0);
        assert!(min.contains(1.0));
        assert!(min.contains(4.0));

        let max = a.max(b);
        assert!(max.lower() <= 3.0);
        assert!(max.upper() >= 5.0);
        assert!(max.contains(3.0));
        assert!(max.contains(5.0));
    }

    #[test]
    fn contains_and_sign_checks() {
        let a = Interval::new(1.0, 2.0).unwrap();
        assert!(a.contains(1.5));
        assert!(!a.contains(3.0));
        assert!(a.is_non_negative());
        assert!(!a.is_non_positive());

        let b = Interval::new(-2.0, -1.0).unwrap();
        assert!(!b.is_non_negative());
        assert!(b.is_non_positive());
    }

    #[test]
    fn deserialization_validates() {
        let bad = r#"{"lower":2.0,"upper":1.0}"#;
        assert!(serde_json::from_str::<Interval>(bad).is_err());
        let good = r#"{"lower":1.0,"upper":2.0}"#;
        assert!(serde_json::from_str::<Interval>(good).is_ok());
    }

    #[test]
    fn outward_rounding_is_conservative() {
        // Verifica que o resultado exato está sempre contido no intervalo.
        // 0.1 + 0.2 = 0.30000000000000004 em f64, mas o intervalo deve
        // conter o valor matemático exato 0.3.
        let a = Interval::point(0.1).unwrap();
        let b = Interval::point(0.2).unwrap();
        let c = a.add_interval(b);
        assert!(c.lower() <= 0.3);
        assert!(c.upper() >= 0.30000000000000004);
    }
}
