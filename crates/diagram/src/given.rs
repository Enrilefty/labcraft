//! Whether a run gave an input of the function another value than its default (notation 6.1): the default as the file writes
//! it against the text of the value of the trace, part by part, so that `1500 mA` is `1.5 A`.

use std::iter::Peekable;
use std::str::Chars;

use labcraft_types::{MAX_NESTING, parse_unit};

/// A part of the text of a value.
#[derive(Clone, Debug, PartialEq)]
enum Part {
    /// A number, exact when it is an integer, and its unit, empty without one.
    Number(f64, Option<i128>, String),
    /// A text, between its quotes, as it is written.
    Text(String),
    /// `true`, `none`, `Verdict.Pass`.
    Word(String),
    Mark(char),
}

/// Whether `given` is another value of the type `ty` than `default`; none when their texts do not say it: a struct, whose text may
/// leave fields out, a text with an escape, two scales of temperature, a complex number, which is written in more than one way.
pub(crate) fn differs(default: &str, given: &str, ty: &str) -> Option<bool> {
    let (parts, others) = (parts(default), parts(given));
    // A type that the project declares may hold an `f32`.
    let double = ["f64", "duration", "timestamp"].iter().any(|name| ty.contains(name));
    let undecided = parts.contains(&Part::Mark('{')) || ["c64", "c128"].iter().any(|name| ty.contains(name));
    for (part, other) in parts.iter().zip(&others) {
        let same = match (part, other) {
            (Part::Number(a, Some(m), unit), Part::Number(b, Some(n), other)) if unit == other => m == n || (double && a == b),
            (Part::Number(a, _, unit), Part::Number(b, _, other)) => same_number((*a, unit), (*b, other), double)?,
            (Part::Text(a), Part::Text(b)) if a != b && (a.contains('\\') || b.contains('\\')) => return None,
            // Of one type, a variant is its name: before it, the library is written or not, and the type may be an alias (spec 3.2).
            (Part::Word(a), Part::Word(b)) => last(a) == last(b),
            (Part::Text(a), Part::Text(b)) => a == b,
            (Part::Mark(a), Part::Mark(b)) => a == b,
            (Part::Mark(_), _) | (_, Part::Mark(_)) => false,
            _ => return None,
        };
        if !same {
            return (!undecided).then_some(true);
        }
    }
    if parts.len() == others.len() { Some(false) } else { (!undecided).then_some(true) }
}

fn last(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

/// `double`: whether the run holds it as an `f64`; else it may be an `f32`, which rounds what the file writes.
fn same_number((a, unit): (f64, &str), (b, other): (f64, &str), double: bool) -> Option<bool> {
    let within = |a: f64, b: f64, of: f64| a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= of * a.abs().max(b.abs());
    let single = 3e-7;
    if unit == other {
        return Some(within(a, b, if double { 0.0 } else { single }));
    }
    // A bare number and one with a unit: the type gives the unit, not the text.
    let read = |unit: &str| parse_unit(unit, MAX_NESTING).ok();
    let (from, to) = (read(unit)?, read(other)?);
    if !from.same_dimension(&to) {
        return Some(false);
    }
    if from.is_temperature_scale() || to.is_temperature_scale() {
        return None;
    }
    let (numerator, denominator) = from.scale_ratio(&to);
    // The run converts by its own order of operations: the last bits may differ.
    Some(within(a * numerator / denominator, b, if double { 1e-12 } else { single }))
}

fn parts(text: &str) -> Vec<Part> {
    let mut found = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        let negative = c == '-' && chars.clone().nth(1).is_some_and(|next| next.is_ascii_digit());
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            found.push(Part::Text(quoted(&mut chars)));
        } else if c.is_ascii_digit() || negative {
            found.push(number(&mut chars));
        } else if c.is_alphabetic() || c == '_' {
            found.push(Part::Word(run_of(&mut chars, |c| c.is_alphanumeric() || c == '_' || c == '.')));
        } else {
            chars.next();
            found.push(Part::Mark(c));
        }
    }
    found
}

fn run_of(chars: &mut Peekable<Chars<'_>>, mut holds: impl FnMut(char) -> bool) -> String {
    std::iter::from_fn(|| chars.next_if(|&c| holds(c))).collect()
}

fn quoted(chars: &mut Peekable<Chars<'_>>) -> String {
    chars.next();
    let mut text = String::new();
    let mut escaped = false;
    for c in chars.by_ref() {
        if c == '"' && !escaped {
            break;
        }
        escaped = c == '\\' && !escaped;
        text.push(c);
    }
    text
}

/// A number, then its unit after one space; a word when its digits do not read.
fn number(chars: &mut Peekable<Chars<'_>>) -> Part {
    let mut digits = String::new();
    while let Some(&c) = chars.peek() {
        let of_an_exponent = matches!(c, '-' | '+') && digits.ends_with(['e', 'E']) && !digits.contains('x');
        if !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.') || of_an_exponent || (c == '-' && digits.is_empty())) {
            break;
        }
        digits.push(c);
        chars.next();
    }
    let written = digits.trim_start_matches('-');
    let plain = written.replace('_', "");
    let negative = digits.starts_with('-');
    let whole = labcraft_types::integer::value(negative, written);
    let real = plain.parse::<f64>().ok().map(|real| if negative { -real } else { real });
    let Some(value) = real.or(whole.map(|n| n as f64)) else { return Part::Word(digits) };
    let mut after = chars.clone();
    // A unit starts with a name, a `(` or the `1` of `1/min` (spec 14).
    let unit = after.next() == Some(' ') && after.next().is_some_and(|c| c.is_alphabetic() || matches!(c, '°' | '%' | '(' | '1'));
    if unit {
        chars.next();
    }
    // Up to the `)` that closes what holds the number, not one of the unit itself, `W/(m*K)`.
    let mut open = 0u32;
    let in_the_unit = |c: char| {
        match c {
            '(' => open += 1,
            ')' if open == 0 => return false,
            ')' => open -= 1,
            _ => {}
        }
        !c.is_whitespace() && !matches!(c, ',' | ']' | '}')
    };
    Part::Number(value, whole, if unit { run_of(chars, in_the_unit) } else { String::new() })
}

#[cfg(test)]
mod tests {
    use super::differs;

    /// By hand: 1500 mA are 1.5 A, 300 ms are 0.3 s; the `f32` nearest to 0.123456789 is written 0.12345679, and that nearest to a third
    /// of a volt 0.33333334.
    #[test]
    fn a_default_is_the_value_given_however_it_is_written() {
        for (default, given, ty) in [
            ("1.5 A", "1.5 A", "f64[A]"),
            ("1500 mA", "1.5 A", "f64[A]"),
            ("300 ms", "0.3 s", "duration"),
            ("1_000", "1000", "i32"),
            ("0xFF", "255", "u8"),
            ("-1e-3", "-0.001", "f64"),
            ("9007199254740993", "9007199254740992", "f64"),
            ("0.123456789", "0.12345679", "f32"),
            ("333.3333333 mV", "0.33333334 V", "f32[V]"),
            ("true", "true", "bool"),
            ("\"SIM::DMM0\"", "\"SIM::DMM0\"", "string"),
            ("Verdict.Pass", "plan.Verdict.Pass", "plan.Verdict"),
            ("A.Pass", "Verdict.Pass", "A"),
            ("60 1/min", "1.0 1/s", "f64[1/s]"),
            ("2 (m/s)", "2.0 m/s", "f64[m/s]"),
            ("Reading.Value(1000 mV)", "Reading.Value(1.0 V)", "Reading"),
            ("[1, 2]", "[1.0, 2.0]", "[f64]"),
            ("Limits { low: 1 V }", "Limits { low: 1.0 V }", "Limits"),
        ] {
            assert_eq!(differs(default, given, ty), Some(false), "{default} and {given}");
        }
    }

    #[test]
    fn another_value_differs() {
        for (default, given, ty) in [
            ("1.5 A", "1.6 A", "f64[A]"),
            ("1500 mA", "1.6 A", "f64[A]"),
            ("0.123456789", "0.12345679", "f64"),
            ("0.5", "0.500001", "f32"),
            ("9007199254740993", "9007199254740992", "i64"),
            ("-0x10", "16", "i32"),
            ("true", "false", "bool"),
            ("\"a\"", "\"b\"", "string"),
            ("\"x {y}\"", "\"other\"", "string"),
            ("Verdict.Pass", "Verdict.Fail", "Verdict"),
            ("A.Pass", "Verdict.Fail", "A"),
            ("60 1/min", "2.0 1/s", "f64[1/s]"),
            ("Reading.Value(1000 mV)", "Reading.Value(2.0 V)", "Reading"),
            ("5 W/(m*K)", "6 W/(m*K)", "f64[W/(m*K)]"),
            ("[1, 2]", "[1.0, 2.0, 3.0]", "[f64]"),
            ("[]", "[1.0]", "[f64]"),
        ] {
            assert_eq!(differs(default, given, ty), Some(true), "{default} and {given}");
        }
    }

    #[test]
    fn what_the_texts_do_not_say_is_left_open() {
        for (default, given, ty) in [
            ("Limits { low: 1 V }", "Limits { low: 1.0 V, high: 2.0 V }", "Limits"),
            ("25 \u{b0}C", "298.15 K", "f64[K]"),
            ("\"\\n\"", "\"\u{21b5}\"", "string"),
            ("1.0", "1.0 + 0.0i", "c64"),
            ("LIMIT", "3.0", "f64"),
        ] {
            assert_eq!(differs(default, given, ty), None, "{default} and {given}");
        }
    }
}
