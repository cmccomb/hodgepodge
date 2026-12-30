//! Normalize a force logger reading to newtons.
//! Run `cargo run --example normalize_force -- 2.5 kN`.

use hodgepodge::{SiDerivedUnit, SiPrefix};

fn main() -> Result<(), String> {
    let fields: Vec<_> = std::env::args().skip(1).collect();
    let [value, symbol] = fields.as_slice() else {
        return Err("usage: normalize_force <value> <unit symbol>".into());
    };
    let reading: f64 = value
        .parse()
        .map_err(|_| format!("invalid force reading {value:?}"))?;
    let (prefix, unit) = SiDerivedUnit::from_prefixed_symbol(symbol)
        .ok_or_else(|| format!("unknown SI derived-unit symbol {symbol:?}"))?;
    if unit != SiDerivedUnit::Newton {
        return Err(format!(
            "expected a newton-based force unit, got {symbol} ({})",
            unit.quantity_label()
        ));
    }

    let newtons = reading * prefix.map_or(1.0, SiPrefix::scale_factor);
    if !newtons.is_finite() {
        return Err(format!(
            "{value} {symbol} must give a finite force in newtons"
        ));
    }
    println!("{newtons} {}", unit.symbol());
    Ok(())
}
