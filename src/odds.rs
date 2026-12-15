use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;

use crate::{
    ConversionConfig, ConversionError, american_to_decimal_custom, american_to_fractional_custom,
    decimal_to_american_custom, decimal_to_fractional_custom, fractional_to_american_custom,
    fractional_to_decimal,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Odds {
    American(i32),
    Decimal(Decimal),
    Fractional { num: u32, den: u32 },
}

/// Error returned when parsing a fractional odds string (e.g. `"4/5"`) fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseOddsError {
    /// The string contains no `/` separating numerator and denominator.
    MissingSlash,
    /// The numerator or denominator is not a valid non-negative integer
    /// (this includes a second `/`, as in `4/5/6`).
    InvalidNumber,
    /// The numerator is zero: 0/n odds pay nothing and no conversion accepts them.
    NumeratorZero,
    /// The denominator is zero.
    DenominatorZero,
}

impl fmt::Display for ParseOddsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseOddsError::MissingSlash => {
                write!(f, "expected fractional odds in the form `num/den`")
            }
            ParseOddsError::InvalidNumber => {
                write!(f, "numerator and denominator must be non-negative integers")
            }
            ParseOddsError::NumeratorZero => {
                write!(f, "fractional odds numerator cannot be zero")
            }
            ParseOddsError::DenominatorZero => {
                write!(f, "fractional odds denominator cannot be zero")
            }
        }
    }
}

impl std::error::Error for ParseOddsError {}

/// Parse a fractional odds string such as `"4/5"` or `"1/1"` into [`Odds::Fractional`].
///
/// Surrounding whitespace (around the whole string and either side of the `/`) is ignored.
/// A zero numerator or denominator is rejected, as no conversion accepts it.
/// Only the fractional form is accepted; use the [`From`] impls for the other formats.
///
/// ```
/// use oddsidizer::{Odds, ParseOddsError};
///
/// assert_eq!("4/5".parse::<Odds>(), Ok(Odds::Fractional { num: 4, den: 5 }));
/// assert_eq!("4/0".parse::<Odds>(), Err(ParseOddsError::DenominatorZero));
/// ```
impl FromStr for Odds {
    type Err = ParseOddsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (num, den) = s.split_once('/').ok_or(ParseOddsError::MissingSlash)?;
        let num = num
            .trim()
            .parse::<u32>()
            .map_err(|_| ParseOddsError::InvalidNumber)?;
        let den = den
            .trim()
            .parse::<u32>()
            .map_err(|_| ParseOddsError::InvalidNumber)?;

        if den == 0 {
            return Err(ParseOddsError::DenominatorZero);
        }
        if num == 0 {
            return Err(ParseOddsError::NumeratorZero);
        }

        Ok(Odds::Fractional { num, den })
    }
}

impl From<i32> for Odds {
    fn from(value: i32) -> Self {
        Self::American(value)
    }
}

impl From<Decimal> for Odds {
    fn from(value: Decimal) -> Self {
        Self::Decimal(value)
    }
}

impl From<(u32, u32)> for Odds {
    fn from((num, den): (u32, u32)) -> Self {
        Self::Fractional { num, den }
    }
}

impl Odds {
    /// Convert from decimal or fractional to american using default parameters. If already american, just return the value.
    pub fn to_american(&self) -> Result<i32, ConversionError> {
        self.to_american_custom(&ConversionConfig::default())
    }

    /// Convert from decimal or fractional to american using custom parameters. If already american, just return the value.
    pub fn to_american_custom(&self, config: &ConversionConfig) -> Result<i32, ConversionError> {
        match self {
            Odds::American(inner) => Ok(*inner),
            Odds::Decimal(decimal) => decimal_to_american_custom(*decimal, config),
            Odds::Fractional { num, den } => fractional_to_american_custom(*num, *den, config),
        }
    }

    /// Convert from american or decimal to fractional using default parameters. If already fractional, just return the value.
    pub fn to_fractional(&self) -> Result<(u32, u32), ConversionError> {
        self.to_fractional_custom(&ConversionConfig::default())
    }

    /// Convert from american or decimal to fractional using custom parameters. If already fractional, just return the value.
    pub fn to_fractional_custom(
        &self,
        config: &ConversionConfig,
    ) -> Result<(u32, u32), ConversionError> {
        match self {
            Odds::American(inner) => american_to_fractional_custom(*inner, config),
            Odds::Decimal(decimal) => decimal_to_fractional_custom(*decimal, config),
            Odds::Fractional { num, den } => {
                if *den > 0 {
                    Ok((*num, *den))
                } else {
                    Err(ConversionError::DenominatorZero)
                }
            }
        }
    }

    /// Convert from american or fractional to decimal using default parameters. If already decimal, just return the value.
    pub fn to_decimal(&self) -> Result<Decimal, ConversionError> {
        self.to_decimal_custom(&ConversionConfig::default())
    }

    /// Convert from american or fractional to decimal using custom parameters. If already decimal, just return the value.
    pub fn to_decimal_custom(&self, config: &ConversionConfig) -> Result<Decimal, ConversionError> {
        match self {
            Odds::American(inner) => american_to_decimal_custom(*inner, config),
            Odds::Decimal(decimal) => {
                if *decimal > Decimal::ONE {
                    Ok(*decimal)
                } else {
                    Err(ConversionError::InvalidDecimal)
                }
            }
            Odds::Fractional { num, den } => fractional_to_decimal(*num, *den),
        }
    }

    /// Convert from american or decimal to fractional using default parameters
    /// (if already fractional, just take the value) and format to string.
    pub fn to_fractional_str(&self) -> Result<String, ConversionError> {
        self.to_fractional_str_custom(&ConversionConfig::default())
    }

    /// Convert from american or decimal to fractional using custom parameters
    /// (if already fractional, just take the value) and format to string.
    pub fn to_fractional_str_custom(
        &self,
        config: &ConversionConfig,
    ) -> Result<String, ConversionError> {
        let (num, den) = self.to_fractional_custom(config)?;
        Ok(format!("{num}/{den}"))
    }

    /// Convert from american or fractional to decimal using default parameters
    /// (if already decimal, just take the value) and format to string
    /// rounded to 2 decimal places.
    pub fn to_decimal_str(&self) -> Result<String, ConversionError> {
        self.to_decimal_str_custom(&ConversionConfig::default())
    }

    /// Convert from american or fractional to decimal using custom parameters
    /// (if already decimal, just take the value) and format to string
    /// rounded to 2 decimal places with the config's rounding strategy.
    pub fn to_decimal_str_custom(
        &self,
        config: &ConversionConfig,
    ) -> Result<String, ConversionError> {
        let decimal = self.to_decimal_custom(config)?;
        Ok(format!(
            "{:.2}",
            decimal.round_dp_with_strategy(2, config.rounding_strategy)
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::testing_helpers::assert_decimal_ok_eq;

    use super::*;
    use rust_decimal_macros::dec;

    // --- Tests for From/Into Implementations ---

    #[test]
    fn test_from_primitives_to_odds() {
        // From<i32>
        if let Odds::American(val) = Odds::from(150) {
            assert_eq!(val, 150);
        } else {
            panic!("Expected Odds::American");
        }

        // From<Decimal>
        if let Odds::Decimal(val) = Odds::from(dec!(3.33)) {
            assert_eq!(val, dec!(3.33));
        } else {
            panic!("Expected Odds::Decimal");
        }

        // From<(u32, u32)>
        if let Odds::Fractional { num, den } = Odds::from((7, 2)) {
            assert_eq!(num, 7);
            assert_eq!(den, 2);
        } else {
            panic!("Expected Odds::Fractional");
        }
    }

    #[test]
    fn test_odds_debug_and_eq() {
        assert_eq!(Odds::from((4, 5)), Odds::Fractional { num: 4, den: 5 });
        assert_eq!(Odds::from(dec!(1.50)), Odds::Decimal(dec!(1.5)));
        assert_ne!(Odds::from(150), Odds::from(-150));

        // Equality compares the stored representation, not the price
        assert_ne!(Odds::from((2, 4)), Odds::from((1, 2)));
        assert_ne!(Odds::from(100), Odds::from(dec!(2.0)));

        assert_eq!(format!("{:?}", Odds::from(150)), "American(150)");
    }

    #[test]
    fn test_from_odds_to_i32() {
        let american = Odds::American(-110);
        let decimal = Odds::Decimal(dec!(3.5));
        let fractional = Odds::Fractional { num: 9, den: 1 };
        let invalid_decimal = Odds::Decimal(dec!(1.0));

        assert_eq!(american.to_american(), Ok(-110));
        assert_eq!(decimal.to_american(), Ok(250));
        assert_eq!(fractional.to_american(), Ok(900));
        assert_eq!(
            invalid_decimal.to_american(),
            Err(ConversionError::InvalidDecimal)
        );
    }

    #[test]
    fn test_from_odds_to_fractional_tuple() {
        let american = Odds::American(-150);
        let decimal = Odds::Decimal(dec!(1.25));
        let fractional = Odds::Fractional { num: 9, den: 1 };
        let invalid_american = Odds::American(0);

        assert_eq!(american.to_fractional(), Ok((4, 6)));

        assert_eq!(
            american.to_fractional_custom(&ConversionConfig::default().no_lookup()),
            Ok((2, 3))
        );

        assert_eq!(decimal.to_fractional(), Ok((1, 4)));
        assert_eq!(fractional.to_fractional(), Ok((9, 1)));

        assert_eq!(
            invalid_american.to_fractional(),
            Err(ConversionError::AmericanZero)
        );
    }

    #[test]
    fn test_from_odds_to_decimal() {
        let american = Odds::American(200);
        let decimal = Odds::Decimal(dec!(1.75));
        let fractional = Odds::Fractional { num: 1, den: 2 };
        let invalid_american = Odds::American(0);

        assert_decimal_ok_eq(american.to_decimal(), dec!(3.0));
        assert_decimal_ok_eq(decimal.to_decimal(), dec!(1.75));
        assert_decimal_ok_eq(fractional.to_decimal(), dec!(1.5));

        assert_eq!(
            invalid_american.to_decimal(),
            Err(ConversionError::AmericanZero)
        );
    }

    #[test]
    fn test_to_fractional_str() {
        // From American
        assert_eq!(Odds::American(-200).to_fractional_str().unwrap(), "1/2");
        assert_eq!(Odds::American(250).to_fractional_str().unwrap(), "5/2");

        assert_eq!(Odds::American(-150).to_fractional_str().unwrap(), "4/6");

        assert_eq!(
            Odds::American(-150)
                .to_fractional_str_custom(&ConversionConfig::default().no_lookup())
                .unwrap(),
            "2/3"
        );

        // From Decimal
        assert_eq!(Odds::Decimal(dec!(1.5)).to_fractional_str().unwrap(), "1/2");
        assert_eq!(Odds::Decimal(dec!(3.5)).to_fractional_str().unwrap(), "5/2");
        assert_eq!(
            Odds::Decimal(dec!(2.25)).to_fractional_str().unwrap(),
            "5/4"
        );

        // From Fractional (passthrough)
        assert_eq!(
            Odds::Fractional { num: 7, den: 2 }
                .to_fractional_str()
                .unwrap(),
            "7/2"
        );
        assert_eq!(
            Odds::Fractional { num: 1, den: 1 }
                .to_fractional_str()
                .unwrap(),
            "1/1"
        );

        // Error cases
        assert!(Odds::American(0).to_fractional_str().is_err());
        assert!(Odds::Decimal(dec!(0.9)).to_fractional_str().is_err());
        assert!(
            Odds::Fractional { num: 1, den: 0 }
                .to_fractional_str()
                .is_err()
        );
    }

    #[test]
    fn test_to_decimal_str() {
        // From American
        assert_eq!(Odds::American(-500).to_decimal_str().unwrap(), "1.20");
        assert_eq!(Odds::American(200).to_decimal_str().unwrap(), "3.00");
        assert_eq!(Odds::American(-110).to_decimal_str().unwrap(), "1.91"); // Tests rounding

        // From Decimal
        assert_eq!(Odds::Decimal(dec!(4.0)).to_decimal_str().unwrap(), "4.00");
        assert_eq!(Odds::Decimal(dec!(2.75)).to_decimal_str().unwrap(), "2.75");
        assert_eq!(
            Odds::Decimal(dec!(1.3333)).to_decimal_str().unwrap(),
            "1.33"
        ); // Tests rounding

        // From Fractional
        assert_eq!(
            Odds::Fractional { num: 1, den: 2 }
                .to_decimal_str()
                .unwrap(),
            "1.50"
        );
        assert_eq!(
            Odds::Fractional { num: 4, den: 1 }
                .to_decimal_str()
                .unwrap(),
            "5.00"
        );
        assert_eq!(
            Odds::Fractional { num: 2, den: 3 }
                .to_decimal_str()
                .unwrap(),
            "1.67"
        ); // Tests rounding

        // Custom rounding strategy (regression: the config's strategy was ignored)
        let round_down =
            ConversionConfig::default().rounding_strategy(rust_decimal::RoundingStrategy::ToZero);
        assert_eq!(
            Odds::Decimal(dec!(1.666))
                .to_decimal_str_custom(&round_down)
                .unwrap(),
            "1.66"
        );
        assert_eq!(Odds::Decimal(dec!(1.666)).to_decimal_str().unwrap(), "1.67");

        // Error cases
        assert!(Odds::American(0).to_decimal_str().is_err());
        assert!(Odds::Decimal(dec!(-2.0)).to_decimal_str().is_err());
        assert!(
            Odds::Fractional { num: 1, den: 0 }
                .to_decimal_str()
                .is_err()
        );
    }

    #[test]
    fn test_fractional_from_str() {
        assert_eq!(
            "4/5".parse::<Odds>(),
            Ok(Odds::Fractional { num: 4, den: 5 })
        );
        // Surrounding whitespace is tolerated.
        assert_eq!(
            " 5 / 2 ".parse::<Odds>(),
            Ok(Odds::Fractional { num: 5, den: 2 })
        );

        // Valid fractions convert to the expected decimal.
        assert_decimal_ok_eq("4/5".parse::<Odds>().unwrap().to_decimal(), dec!(1.8));
        assert_decimal_ok_eq("1/1".parse::<Odds>().unwrap().to_decimal(), dec!(2.0));

        let invalid = [
            ("45", ParseOddsError::MissingSlash),
            ("abc", ParseOddsError::MissingSlash),
            ("a/5", ParseOddsError::InvalidNumber),
            ("4/b", ParseOddsError::InvalidNumber),
            ("-4/5", ParseOddsError::InvalidNumber),
            ("4/5/6", ParseOddsError::InvalidNumber),
            // Zero parts: no conversion accepts them, so parsing rejects them up front
            ("4/0", ParseOddsError::DenominatorZero),
            ("0/1", ParseOddsError::NumeratorZero),
            ("0/0", ParseOddsError::DenominatorZero),
        ];

        for (input, expected) in invalid {
            assert_eq!(input.parse::<Odds>(), Err(expected), "Failed on {input:?}");
        }
    }
}
