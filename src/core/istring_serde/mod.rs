use implicit_clone::unsync::IString;
use serde::{Deserialize, Deserializer, Serializer};

pub fn serialize<S>(value: &IString, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_str(value)
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<IString, D::Error>
where
    D: Deserializer<'de>,
{
    String::deserialize(deserializer).map(IString::from)
}
