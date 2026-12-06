use std::{
    collections::HashMap,
    time::{self, Instant},
};

use crate::resp::Resp;

struct Variable {
    value: String,
    expiry: Option<Instant>,
}

pub struct Engine {
    variables: HashMap<String, Variable>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn set_var(&mut self, name: String, value: String) {
        self.variables.insert(
            name,
            Variable {
                value,
                expiry: None,
            },
        );
    }

    pub fn set_expiryng_var(&mut self, name: String, value: String, expiry: Instant) {
        self.variables.insert(
            name,
            Variable {
                value,
                expiry: Some(expiry),
            },
        );
    }
    pub fn get_var(&self, name: &str) -> Option<String> {
        let v = self.variables.get(name)?;
        match v.expiry {
            Some(expiration) if Instant::now() >= expiration => None,
            _ => Some(v.value.clone()),
        }
    }
}
