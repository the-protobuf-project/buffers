//! Integer fields as yaml.v3 reads them.
//!
//! yaml.v3 gives an `int` field any scalar that resolves to an integer or a
//! float, and a float is truncated: `1.0`, `1e3` and `5.5` are accepted as 1,
//! 1000 and 5. A quoted number, a boolean, a sequence or a mapping is refused.
//! serde-saphyr's own integer path refuses floats, so these fields are read
//! through `deserialize_any`, which hands over the resolved scalar.

use serde::de::{self, Deserializer, Visitor};
use std::fmt;

/// Reads a field that is a Go `int` (64 bits).
pub fn int<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    d.deserialize_any(IntVisitor {
        go: "int",
        min: i64::MIN,
        max: i64::MAX,
    })
}

/// Reads a field that is a Go `int32`.
pub fn int32<'de, D: Deserializer<'de>>(d: D) -> Result<i32, D::Error> {
    let v = d.deserialize_any(IntVisitor {
        go: "int32",
        min: i64::from(i32::MIN),
        max: i64::from(i32::MAX),
    })?;
    Ok(v as i32)
}

/// yaml.v3 shows at most 10 bytes of a scalar: longer ones are cut to 7 and `...`.
fn shorten(text: &str) -> String {
    if text.len() <= 10 {
        return text.to_string();
    }
    let head = String::from_utf8_lossy(&text.as_bytes()[..7]).into_owned();
    format!("{head}...")
}

/// Accepts what yaml.v3 accepts for an integer field.
struct IntVisitor {
    /// The Go type name, for the error text.
    go: &'static str,
    /// Smallest value that fits.
    min: i64,
    /// Largest value that fits.
    max: i64,
}

impl IntVisitor {
    /// `cannot unmarshal !!KIND \`TEXT\` into TYPE`, the tail of yaml.v3's sentence.
    fn refuse<E: de::Error>(&self, kind: &str, text: &str) -> E {
        E::custom(format!(
            "cannot unmarshal {kind} `{}` into {}",
            shorten(text),
            self.go
        ))
    }
}

impl<'de> Visitor<'de> for IntVisitor {
    type Value = i64;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "an integer")
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<i64, E> {
        if v < self.min || v > self.max {
            return Err(self.refuse("!!int", &v.to_string()));
        }
        Ok(v)
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<i64, E> {
        match i64::try_from(v) {
            Ok(i) => self.visit_i64(i),
            Err(_) => Err(self.refuse("!!int", &v.to_string())),
        }
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<i64, E> {
        // Go: `resolved <= math.MaxInt64 && !out.OverflowInt(int64(resolved))`;
        // a NaN fails the comparison, and the conversion saturates like Go's.
        let text = if v.is_infinite() {
            if v > 0.0 { ".inf" } else { "-.inf" }.to_string()
        } else if v.is_nan() {
            ".nan".to_string()
        } else {
            v.to_string()
        };
        if v.is_nan() || v >= i64::MAX as f64 {
            return Err(self.refuse("!!float", &text));
        }
        let i = v as i64;
        if i < self.min || i > self.max {
            return Err(self.refuse("!!float", &text));
        }
        Ok(i)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<i64, E> {
        Err(self.refuse("!!bool", &v.to_string()))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<i64, E> {
        Err(self.refuse("!!str", v))
    }

    fn visit_unit<E: de::Error>(self) -> Result<i64, E> {
        Ok(0)
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, _: A) -> Result<i64, A::Error> {
        Err(de::Error::custom(format!(
            "cannot unmarshal !!seq into {}",
            self.go
        )))
    }

    fn visit_map<A: de::MapAccess<'de>>(self, _: A) -> Result<i64, A::Error> {
        Err(de::Error::custom(format!(
            "cannot unmarshal !!map into {}",
            self.go
        )))
    }
}
