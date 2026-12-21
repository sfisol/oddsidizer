<!-- markdownlint-configure-file { "no-duplicate-heading": { "siblings_only": true } } -->

<!-- markdownlint-disable-next-line first-line-h1 -->
## 0.1.1 - 2026-12-21

### Breaking

- `fractional_to_decimal` returns `InvalidDecimal` for a zero numerator instead of 1.0.

### Added

- `FromStr` for `Odds`: parses fractional strings such as `4/5`, failing with `ParseOddsError`.
- `RaceDistance::format(separator)` formats a distance with a custom separator.
- `Display`, `std::error::Error`, `Clone` and `Eq` for `ConversionError`; `Debug`, `PartialEq` and `Eq` for `Odds`.

### Fixed

- `decimal_to_fractional_plain` returned a zero denominator for whole numbers and over-reduced other fractions.
- Conversions truncated, zeroed or panicked on out-of-range decimals instead of returning `DecimalOverflow`.
- `american_to_fractional_custom` ignored the passed config after an American lookup miss.
- `Odds::to_decimal_str_custom` ignored the config's rounding strategy.

### Internals

- Package metadata (`repository`, `documentation`) and README badges.
- Dependencies updated.

## 0.1.0 - 2025-11-06

- odds: american, decimal and fractional, formats producing pretty and traditional fractions for display,
- race distance (miles, furlongs, yards).
- lookup tables
- fractional rounding
