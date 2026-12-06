use std::{
    cmp::{max, min},
    collections::{HashMap, VecDeque},
    time::Instant,
};

use crate::engine::Value::List;

pub enum Value {
    String(String),
    List(VecDeque<String>),
}

struct Entry {
    value: Value,
    expires_at: Option<Instant>,
}

impl Entry {
    fn is_expired(&self) -> bool {
        matches!(self.expires_at, Some(t) if Instant::now() >= t)
    }
}

pub struct Engine {
    keyspace: HashMap<String, Entry>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            keyspace: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        self.insert(key, Value::String(value), None);
    }

    pub fn set_with_expiry(&mut self, key: String, value: String, expires_at: Instant) {
        self.insert(key, Value::String(value), Some(expires_at));
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        let entry = self.keyspace.get(key)?;
        if entry.is_expired() {
            None
        } else {
            Some(&entry.value)
        }
    }

    pub fn pop(&mut self, key: &str) -> Option<String> {
        match self.keyspace.get_mut(key) {
            Some(entry) => match &mut entry.value {
                List(items) => {
                    return items.pop_front();
                }
                Value::String(_) => todo!(),
            },
            _ => todo!(),
        }
    }

    pub fn rpush(&mut self, key: String, value: String) -> Option<usize> {
        if self.keyspace.get(&key).is_some_and(Entry::is_expired) {
            self.keyspace.remove(&key);
        }
        let entry = self.keyspace.entry(key).or_insert_with(|| Entry {
            value: Value::List(VecDeque::new()),
            expires_at: None,
        });
        match &mut entry.value {
            Value::List(list) => {
                list.push_back(value);
                Some(list.len())
            }
            Value::String(_) => None,
        }
    }

    pub fn lpush(&mut self, key: String, value: String) -> Option<usize> {
        if self.keyspace.get(&key).is_some_and(Entry::is_expired) {
            self.keyspace.remove(&key);
        }
        let entry = self.keyspace.entry(key).or_insert_with(|| Entry {
            value: Value::List(VecDeque::new()),
            expires_at: None,
        });
        match &mut entry.value {
            Value::List(list) => {
                list.insert(0, value);
                Some(list.len())
            }
            Value::String(_) => None,
        }
    }

    pub fn lrange(&self, key: String, a: isize, b: isize) -> Vec<Value> {
        let mut values = vec![];
        if !self.keyspace.contains_key(&key) {
            return values;
        }

        if let Some(e) = self.keyspace.get(&key) {
            if let List(list) = &e.value {
                let a = if a < 0 {
                    max(list.len() as isize + a, 0) as usize
                } else {
                    a as usize
                };
                let b = if b < 0 {
                    max(list.len() as isize + b, 0) as usize
                } else {
                    b as usize
                };
                if a >= list.len() {
                    return values;
                }
                if b <= a {
                    return values;
                }
                let b = min(b, list.len() - 1);
                println!("a {} b {}", a, b);
                for element in list.range(a..b) {
                    values.push(Value::String(element.clone()));
                }
            }
        }

        return values;
    }

    fn insert(&mut self, key: String, value: Value, expires_at: Option<Instant>) {
        self.keyspace.insert(key, Entry { value, expires_at });
    }
}
