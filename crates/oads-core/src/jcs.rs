#![forbid(unsafe_code)]
//! RFC 8785 JSON Canonicalization Scheme (JCS) encoder.
//!
//! Uses UTF-16 code-unit key ordering (RFC 8785 §3.2.3) and ECMA-262 ES6
//! number formatting (RFC 8785 §3.2.2.3). Prefer
//! [`JsonValue::try_to_canonical_json`] to fail closed on `NaN`/`Infinity`.

use crate::error::OadsError;
use std::collections::BTreeMap;

/// JSON AST value used for canonical digesting and receipt serialization.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum JsonValue {
    /// JSON `null`.
    Null,
    /// JSON boolean.
    Bool(bool),
    /// Signed 64-bit integer.
    Int(i64),
    /// Unsigned 64-bit integer.
    Uint(u64),
    /// IEEE 754 double-precision float.
    Float(f64),
    /// UTF-8 JSON string.
    Str(String),
    /// Ordered JSON array.
    Array(Vec<JsonValue>),
    /// JSON object (serialized in RFC 8785 UTF-16 code-unit key order).
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    /// Build a [`JsonValue::Object`] from `(key, value)` pairs.
    pub fn object(entries: Vec<(&str, JsonValue)>) -> Self {
        let mut map = BTreeMap::new();
        for (k, v) in entries {
            map.insert(k.to_string(), v);
        }
        Self::Object(map)
    }

    /// Strictly encode this value according to RFC 8785 JCS, rejecting non-finite floats.
    pub fn try_to_canonical_json(&self) -> Result<String, OadsError> {
        let mut out = String::new();
        self.write_canonical(&mut out, true)?;
        Ok(out)
    }

    /// Encode this value according to RFC 8785 JCS.
    ///
    /// Non-finite floats (`NaN`, `Infinity`) are emitted as `null` for infallibility.
    /// Security-sensitive and digest paths should call [`Self::try_to_canonical_json`].
    pub fn to_canonical_json(&self) -> String {
        let mut out = String::new();
        let _ = self.write_canonical(&mut out, false);
        out
    }

    fn write_canonical(&self, out: &mut String, strict: bool) -> Result<(), OadsError> {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Int(n) => out.push_str(&n.to_string()),
            Self::Uint(n) => out.push_str(&n.to_string()),
            Self::Float(f) => match format_es6_f64(*f) {
                Ok(s) => out.push_str(&s),
                Err(err) if strict => return Err(err),
                Err(_) => out.push_str("null"),
            },
            Self::Str(s) => write_escaped_str(s, out),
            Self::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_canonical(out, strict)?;
                }
                out.push(']');
            }
            Self::Object(map) => {
                // RFC 8785 §3.2.3 requires sorting by UTF-16 code units, not UTF-8 bytes.
                let mut entries: Vec<(&String, &JsonValue)> = map.iter().collect();
                entries.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_escaped_str(k, out);
                    out.push(':');
                    v.write_canonical(out, strict)?;
                }
                out.push('}');
            }
        }
        Ok(())
    }
}

/// Format a finite `f64` according to ECMA-262 ES6 `Number.prototype.toString()` / RFC 8785 §3.2.2.3.
///
/// Rejects `NaN`, `+Infinity`, and `-Infinity` with [`OadsError::InvalidSyntax`].
pub fn format_es6_f64(f: f64) -> Result<String, OadsError> {
    if !f.is_finite() {
        return Err(OadsError::InvalidSyntax(
            "non-finite float is not valid in RFC 8785 JCS".into(),
        ));
    }
    if f == 0.0 {
        return Ok("0".to_string());
    }
    let neg = f.is_sign_negative();
    let abs = f.abs();
    let sci = format!("{abs:e}");
    let (mant, exp_str) = sci
        .split_once('e')
        .ok_or_else(|| OadsError::InvalidSyntax(format!("unexpected float format: {sci}")))?;
    let exp: i32 = exp_str
        .parse()
        .map_err(|_| OadsError::InvalidSyntax(format!("unexpected float exponent: {exp_str}")))?;

    let mut digits = String::with_capacity(mant.len());
    for ch in mant.chars() {
        if ch != '.' {
            digits.push(ch);
        }
    }
    while digits.ends_with('0') && digits.len() > 1 {
        digits.pop();
    }

    let k = digits.len() as i32;
    let n = exp + 1;
    let mut out = String::with_capacity(digits.len() + 8);
    if neg {
        out.push('-');
    }

    if k <= n && n <= 21 {
        out.push_str(&digits);
        for _ in 0..(n - k) {
            out.push('0');
        }
    } else if 0 < n && n <= 21 {
        let split = n as usize;
        out.push_str(&digits[..split]);
        out.push('.');
        out.push_str(&digits[split..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        for _ in 0..(-n) {
            out.push('0');
        }
        out.push_str(&digits);
    } else if k == 1 {
        out.push_str(&digits);
        out.push('e');
        out.push(if exp >= 0 { '+' } else { '-' });
        out.push_str(&exp.unsigned_abs().to_string());
    } else {
        out.push_str(&digits[..1]);
        out.push('.');
        out.push_str(&digits[1..]);
        out.push('e');
        out.push(if exp >= 0 { '+' } else { '-' });
        out.push_str(&exp.unsigned_abs().to_string());
    }

    Ok(out)
}

/// Encode a UTF-8 string as a quoted JSON string literal with control characters escaped.
pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    write_escaped_str(s, &mut out);
    out
}

fn write_escaped_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_json_sorts_keys_deterministically() {
        let a = JsonValue::object(vec![
            ("z", JsonValue::Int(1)),
            ("a", JsonValue::Str("ok".into())),
        ]);
        let b = JsonValue::object(vec![
            ("a", JsonValue::Str("ok".into())),
            ("z", JsonValue::Int(1)),
        ]);
        assert_eq!(a.to_canonical_json(), "{\"a\":\"ok\",\"z\":1}");
        assert_eq!(
            a.try_to_canonical_json().unwrap(),
            b.try_to_canonical_json().unwrap()
        );
    }

    #[test]
    fn rfc_8785_utf16_key_ordering() {
        // U+1F600 (😀) encodes to surrogate pair [0xD83D, 0xDE00], which sorts BEFORE
        // U+FB33 (דּ, [0xFB33]) in UTF-16 code units, even though UTF-8 sorts U+FB33 first.
        let obj = JsonValue::object(vec![
            ("\u{fb33}", JsonValue::Int(1)),
            ("\u{1f600}", JsonValue::Int(2)),
        ]);
        assert_eq!(
            obj.try_to_canonical_json().unwrap(),
            "{\"\u{1f600}\":2,\"\u{fb33}\":1}"
        );
    }

    #[test]
    #[allow(clippy::excessive_precision)]
    fn rfc_8785_es6_float_vectors() {
        assert_eq!(format_es6_f64(-0.0).unwrap(), "0");
        assert_eq!(format_es6_f64(0.0).unwrap(), "0");
        assert_eq!(format_es6_f64(1e20).unwrap(), "100000000000000000000");
        assert_eq!(format_es6_f64(1e21).unwrap(), "1e+21");
        assert_eq!(format_es6_f64(1e-6).unwrap(), "0.000001");
        assert_eq!(format_es6_f64(1e-7).unwrap(), "1e-7");
        assert_eq!(
            format_es6_f64(333333333.33333329).unwrap(),
            "333333333.3333333"
        );
        assert!(format_es6_f64(f64::NAN).is_err());
        assert!(format_es6_f64(f64::INFINITY).is_err());
        assert!(format_es6_f64(f64::NEG_INFINITY).is_err());
        assert!(JsonValue::Float(f64::NAN).try_to_canonical_json().is_err());
        assert!(JsonValue::Float(f64::INFINITY)
            .try_to_canonical_json()
            .is_err());
        assert_eq!(JsonValue::Float(f64::NAN).to_canonical_json(), "null");
    }

    #[test]
    fn escape_json_str_escapes_controls() {
        assert_eq!(
            escape_json_str("a\"b\\c\n\t\x01"),
            "\"a\\\"b\\\\c\\n\\t\\u0001\""
        );
    }
}
