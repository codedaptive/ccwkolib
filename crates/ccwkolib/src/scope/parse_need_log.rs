use std::fmt;

use serde::de::{Deserializer as _, MapAccess, Visitor};
use serde_json::{Deserializer, Value};

use super::{NeedEntry, NeedLog};

pub fn parse_need_log(text: &str) -> NeedLog {
    let mut log = NeedLog::default();
    for line in text.split('\n').filter(|line| !line.trim().is_empty()) {
        match decode_line(line) {
            Some(entry) => log.entries.push(entry),
            None => log.unreadable += 1,
        }
    }
    log
}

fn decode_line(line: &str) -> Option<NeedEntry> {
    let mut json = Deserializer::from_str(line);
    let members = json.deserialize_map(MembersVisitor).ok()?;
    json.end().ok()?;
    if members.len() != 3 {
        return None;
    }
    let string = |key: &str| {
        let (_, value) = members.iter().find(|(name, _)| name == key)?;
        value.as_str().map(str::to_string)
    };
    Some(NeedEntry {
        at: string("time")?,
        path: string("path")?,
        actor: string("actor")?,
    })
}

struct MembersVisitor;

impl<'de> Visitor<'de> for MembersVisitor {
    type Value = Vec<(String, Value)>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut members = Vec::new();
        while let Some(member) = map.next_entry()? {
            members.push(member);
        }
        Ok(members)
    }
}
