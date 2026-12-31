use super::model::Value;
use crate::bigint::BigInt;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Null,
    Int(i64),
    Float(u64),
    Big(BigInt),
    Str(Rc<str>),
}

pub struct Dict {
    entries: Vec<(Key, Value)>,
    index: HashMap<Key, usize>,
}

impl Dict {
    pub fn new() -> Self {
        Dict {
            entries: Vec::new(),
            index: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains_key(&self, key: &Key) -> bool {
        self.index.contains_key(key)
    }

    pub fn get(&self, key: &Key) -> Option<&Value> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn insert(&mut self, key: Key, value: Value) {
        if let Some(&i) = self.index.get(&key) {
            self.entries[i].1 = value;
        } else {
            let i = self.entries.len();
            self.index.insert(key.clone(), i);
            self.entries.push((key, value));
        }
    }

    pub fn get_str(&self, key: &str) -> Option<Value> {
        self.index
            .get(&Key::Str(Rc::from(key)))
            .map(|&i| self.entries[i].1.clone())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Key, &Value)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn remove(&mut self, key: &Key) -> Option<Value> {
        let i = self.index.remove(key)?;
        let (_, v) = self.entries.remove(i);
        // rebuild indexes after middle removal
        for (j, (k, _)) in self.entries.iter().enumerate().skip(i) {
            self.index.insert(k.clone(), j);
        }
        Some(v)
    }

    pub fn copy_dict(&self) -> Dict {
        Dict {
            entries: self.entries.clone(),
            index: self.index.clone(),
        }
    }

    pub fn values(&self) -> Vec<Value> {
        self.entries.iter().map(|(_, v)| v.clone()).collect()
    }

    pub fn keys(&self) -> Vec<Value> {
        self.entries.iter().map(|(k, _)| key_to_value(k)).collect()
    }

    pub fn merged(&self, other: &Dict) -> Dict {
        let mut out = self.copy_dict();
        for (k, v) in other.iter() {
            out.insert(k.clone(), v.clone());
        }
        out
    }
}

pub fn key_to_value(k: &Key) -> Value {
    match k {
        Key::Null => Value::Null,
        Key::Int(i) => Value::Int(*i),
        Key::Float(bits) => Value::Float(f64::from_bits(*bits)),
        Key::Big(b) => Value::Big(Rc::new(b.clone())),
        Key::Str(s) => Value::Str(s.clone()),
    }
}

#[allow(clippy::manual_range_contains)]
pub fn key_from_value(v: &Value) -> Result<Key, String> {
    match v {
        Value::Null => Ok(Key::Null),
        Value::Bool(b) => Ok(Key::Int(*b as i64)),
        Value::Int(i) => Ok(Key::Int(*i)),
        Value::Float(f) => {
            let t = f.trunc();
            if f.is_finite() && t == *f && t >= -9223372036854775808.0 && t < 9223372036854775808.0
            {
                Ok(Key::Int(t as i64))
            } else {
                Ok(Key::Float(if *f == 0.0 {
                    0.0f64.to_bits()
                } else {
                    f.to_bits()
                }))
            }
        }
        Value::Big(b) => match b.to_i64() {
            Some(i) => Ok(Key::Int(i)),
            None => Ok(Key::Big((**b).clone())),
        },
        Value::Str(s) => Ok(Key::Str(s.clone())),
        other => Err(format!(
            "unhashable type '{}': dictionary keys must be str, int, float, bool, bigint or null",
            other.type_name()
        )),
    }
}
