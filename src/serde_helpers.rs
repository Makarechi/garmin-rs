//! Lenient (de)serializers for the inconsistent date and time encodings used by
//! the Garmin Connect Personal API.
//!
//! The API sends the same logical value in several shapes depending on the
//! endpoint: timestamps as `2024-03-15T07:30:00.0`, `2024-03-15 07:30:00`,
//! RFC 3339 strings, or epoch milliseconds; UUIDs as strings or as
//! `{"uuid": "..."}` objects. Each module here is used with
//! `#[serde(with = "...")]` on an `Option` field. Serialization always emits the
//! canonical ISO 8601 form, which deserialization accepts, so values round-trip.

use std::fmt;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};
use serde::de::{self, Deserializer, MapAccess, Unexpected, Visitor};
use serde::{Serialize, Serializer};

fn from_millis(millis: i64) -> Option<NaiveDateTime> {
    DateTime::from_timestamp_millis(millis).map(|dt| dt.naive_utc())
}

#[allow(clippy::cast_possible_truncation)]
fn float_millis(millis: f64) -> Option<NaiveDateTime> {
    millis
        .is_finite()
        .then(|| from_millis(millis.round() as i64))
        .flatten()
}

fn parse_timestamp(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f"))
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M"))
        .ok()
        .or_else(|| {
            DateTime::parse_from_rfc3339(s)
                .ok()
                .map(|dt| dt.naive_utc())
        })
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .or_else(|| parse_timestamp(s).map(|dt| dt.date()))
}

fn parse_time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M:%S%.f")
        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M"))
        .ok()
}

/// Implements the shared `Option` handling for a visitor whose `Value` is `Option<T>`.
macro_rules! option_visitor {
    () => {
        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(self)
        }
    };
}

/// `Option<NaiveDateTime>` from an ISO 8601 string or epoch milliseconds.
pub(crate) mod timestamp {
    use super::{
        Deserializer, NaiveDateTime, Serialize, Serializer, Unexpected, Visitor, de, float_millis,
        fmt, from_millis, parse_timestamp,
    };

    struct TimestampVisitor;

    impl<'de> Visitor<'de> for TimestampVisitor {
        type Value = Option<NaiveDateTime>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an ISO 8601 date-time string or epoch milliseconds")
        }

        option_visitor!();

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
            from_millis(v)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Signed(v), &self))
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
            i64::try_from(v)
                .ok()
                .and_then(from_millis)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Unsigned(v), &self))
        }

        fn visit_f64<E: de::Error>(self, v: f64) -> Result<Self::Value, E> {
            float_millis(v)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Float(v), &self))
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            if v.is_empty() {
                return Ok(None);
            }
            parse_timestamp(v)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))
        }
    }

    #[allow(clippy::ref_option, clippy::trivially_copy_pass_by_ref)] // signature required by `#[serde(with)]`
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<NaiveDateTime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NaiveDateTime>, D::Error> {
        deserializer.deserialize_option(TimestampVisitor)
    }
}

/// `Option<NaiveDate>` from `YYYY-MM-DD`, a date-time string, or epoch milliseconds.
pub(crate) mod date {
    use super::{
        Deserializer, NaiveDate, Serialize, Serializer, Unexpected, Visitor, de, float_millis, fmt,
        from_millis, parse_date,
    };

    struct DateVisitor;

    impl<'de> Visitor<'de> for DateVisitor {
        type Value = Option<NaiveDate>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a YYYY-MM-DD date string or epoch milliseconds")
        }

        option_visitor!();

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
            from_millis(v)
                .map(|dt| Some(dt.date()))
                .ok_or_else(|| E::invalid_value(Unexpected::Signed(v), &self))
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
            i64::try_from(v)
                .ok()
                .and_then(from_millis)
                .map(|dt| Some(dt.date()))
                .ok_or_else(|| E::invalid_value(Unexpected::Unsigned(v), &self))
        }

        fn visit_f64<E: de::Error>(self, v: f64) -> Result<Self::Value, E> {
            float_millis(v)
                .map(|dt| Some(dt.date()))
                .ok_or_else(|| E::invalid_value(Unexpected::Float(v), &self))
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            if v.is_empty() {
                return Ok(None);
            }
            parse_date(v)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))
        }
    }

    #[allow(clippy::ref_option, clippy::trivially_copy_pass_by_ref)] // signature required by `#[serde(with)]`
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<NaiveDate>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NaiveDate>, D::Error> {
        deserializer.deserialize_option(DateVisitor)
    }
}

/// `Option<NaiveTime>` from `HH:MM` or `HH:MM:SS[.fff]`.
pub(crate) mod time {
    use super::{
        Deserializer, NaiveTime, Serialize, Serializer, Unexpected, Visitor, de, fmt, parse_time,
    };

    struct TimeVisitor;

    impl<'de> Visitor<'de> for TimeVisitor {
        type Value = Option<NaiveTime>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an HH:MM or HH:MM:SS time string")
        }

        option_visitor!();

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            if v.is_empty() {
                return Ok(None);
            }
            parse_time(v)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))
        }
    }

    #[allow(clippy::ref_option, clippy::trivially_copy_pass_by_ref)] // signature required by `#[serde(with)]`
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<NaiveTime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NaiveTime>, D::Error> {
        deserializer.deserialize_option(TimeVisitor)
    }
}

/// `Option<String>` from a UUID string or a `{"uuid": "..."}` / `{"baseUUID": "..."}` object.
pub(crate) mod uuid {
    use super::{Deserializer, MapAccess, Serialize, Serializer, Visitor, de, fmt};

    struct UuidVisitor;

    impl<'de> Visitor<'de> for UuidVisitor {
        type Value = Option<String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a UUID string or an object containing one")
        }

        option_visitor!();

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            Ok((!v.is_empty()).then(|| v.to_owned()))
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
            Ok((!v.is_empty()).then_some(v))
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut found = None;
            while let Some(key) = map.next_key::<String>()? {
                if found.is_none() && (key == "uuid" || key == "baseUUID") {
                    found = map.next_value::<Option<String>>()?;
                } else {
                    map.next_value::<de::IgnoredAny>()?;
                }
            }
            Ok(found)
        }
    }

    #[allow(clippy::ref_option, clippy::trivially_copy_pass_by_ref)] // signature required by `#[serde(with)]`
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<String>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<String>, D::Error> {
        deserializer.deserialize_option(UuidVisitor)
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    #[serde(default)]
    struct Values {
        #[serde(with = "super::timestamp")]
        timestamp: Option<NaiveDateTime>,
        #[serde(with = "super::date")]
        date: Option<NaiveDate>,
        #[serde(with = "super::time")]
        time: Option<NaiveTime>,
        #[serde(with = "super::uuid")]
        uuid: Option<String>,
    }

    fn parse(value: serde_json::Value) -> Values {
        serde_json::from_value(value).unwrap()
    }

    fn datetime(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f").unwrap()
    }

    #[test]
    fn timestamps_accept_every_garmin_format() {
        let cases = [
            (json!("2024-03-15T07:30:00.0"), "2024-03-15 07:30:00"),
            (json!("2024-03-15T07:30:00.125"), "2024-03-15 07:30:00.125"),
            (json!("2024-03-15T07:30:00"), "2024-03-15 07:30:00"),
            (json!("2024-03-15 07:30:00"), "2024-03-15 07:30:00"),
            (json!("2024-03-15T07:30:00Z"), "2024-03-15 07:30:00"),
            (json!("2024-03-15T00:30:00-07:00"), "2024-03-15 07:30:00"),
            (json!(1_710_487_800_000_i64), "2024-03-15 07:30:00"),
            (json!(1_710_487_800_000.0), "2024-03-15 07:30:00"),
        ];
        for (input, expected) in cases {
            let values = parse(json!({ "timestamp": input }));
            assert_eq!(values.timestamp, Some(datetime(expected)), "input: {input}");
        }
    }

    #[test]
    fn dates_accept_dates_timestamps_and_millis() {
        let expected = NaiveDate::from_ymd_opt(2024, 3, 15);
        for input in [
            json!("2024-03-15"),
            json!("2024-03-15T07:30:00.0"),
            json!(1_710_487_800_000_i64),
        ] {
            assert_eq!(parse(json!({ "date": input })).date, expected);
        }
    }

    #[test]
    fn times_accept_with_and_without_seconds() {
        assert_eq!(
            parse(json!({ "time": "18:59" })).time,
            NaiveTime::from_hms_opt(18, 59, 0)
        );
        assert_eq!(
            parse(json!({ "time": "08:00:00" })).time,
            NaiveTime::from_hms_opt(8, 0, 0)
        );
    }

    #[test]
    fn uuids_accept_strings_and_objects() {
        let id = "3f1c1f4e-2b7a-4d43-9a39-6f0a3c7e5b21";
        for input in [
            json!(id),
            json!({ "uuid": id }),
            json!({ "leastSignificantBits": 1, "baseUUID": id }),
        ] {
            assert_eq!(parse(json!({ "uuid": input })).uuid.as_deref(), Some(id));
        }
    }

    #[test]
    fn missing_null_and_empty_values_are_none() {
        assert_eq!(parse(json!({})), Values::default());
        let nulls = json!({ "timestamp": null, "date": null, "time": null, "uuid": null });
        assert_eq!(parse(nulls), Values::default());
        let empty = json!({ "timestamp": "", "date": "", "time": "", "uuid": "" });
        assert_eq!(parse(empty), Values::default());
    }

    #[test]
    fn invalid_values_are_rejected() {
        for value in [
            json!({ "timestamp": "yesterday" }),
            json!({ "date": "15/03/2024" }),
            json!({ "time": "noon" }),
            json!({ "timestamp": true }),
        ] {
            assert!(serde_json::from_value::<Values>(value).is_err());
        }
    }

    #[test]
    fn values_round_trip() {
        let values = parse(json!({
            "timestamp": 1_710_487_800_123_i64,
            "date": "2024-03-15",
            "time": "18:59",
            "uuid": { "uuid": "abc" },
        }));
        let reparsed = parse(serde_json::to_value(&values).unwrap());
        assert_eq!(reparsed, values);
    }
}
