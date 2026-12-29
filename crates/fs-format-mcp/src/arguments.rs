//! The arguments of a call: one JSON object, its members collected in order.
//!
//! Pattern: Interpreter - a visitor that keeps every member (a map reader would drop a duplicate silently) and gives each value
//! one of three shapes: a text, a list of texts, or the one closed word `Other` for everything this format refuses.

use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};

/// One argument as written.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Argument {
    Text(String),
    /// A list; `None` marks an item that is no text.
    List(Vec<Option<String>>),
    /// An object, its members in order (a name given twice twice).
    Object(Vec<(String, Argument)>),
    /// A number, a bool or null.
    Other,
}

/// The members of the object in the order written, a name given twice twice.
pub(crate) struct Members(pub(crate) Vec<(String, Argument)>);

impl<'de> Deserialize<'de> for Argument {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct One;
        impl<'de> Visitor<'de> for One {
            type Value = Argument;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a text or a list of texts")
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Argument, E> {
                Ok(Argument::Text(value.to_owned()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Argument, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<Item>()? {
                    items.push(item.0);
                }
                Ok(Argument::List(items))
            }
            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Argument, E> {
                Ok(Argument::Other)
            }
            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Argument, E> {
                Ok(Argument::Other)
            }
            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Argument, E> {
                Ok(Argument::Other)
            }
            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Argument, E> {
                Ok(Argument::Other)
            }
            fn visit_unit<E: de::Error>(self) -> Result<Argument, E> {
                Ok(Argument::Other)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Argument, A::Error> {
                let mut members = Vec::new();
                while let Some(entry) = map.next_entry::<String, Argument>()? {
                    members.push(entry);
                }
                Ok(Argument::Object(members))
            }
        }
        deserializer.deserialize_any(One)
    }
}

/// One list item: a text, or `None` for anything else (a nested array and an object are walked and dropped).
struct Item(Option<String>);

impl<'de> Deserialize<'de> for Item {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Argument::deserialize(deserializer).map(|argument| match argument {
            Argument::Text(text) => Self(Some(text)),
            _ => Self(None),
        })
    }
}

impl<'de> Deserialize<'de> for Members {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct All;
        impl<'de> Visitor<'de> for All {
            type Value = Members;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one object of arguments")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members, A::Error> {
                let mut members = Vec::new();
                while let Some(entry) = map.next_entry::<String, Argument>()? {
                    members.push(entry);
                }
                Ok(Members(members))
            }
        }
        deserializer.deserialize_map(All)
    }
}
