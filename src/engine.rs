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
    pub fn get_var(&self, name: &str) -> String {
        if let Some(v) = self.variables.get(name) {
            match v.expiry {
                Some(expiration) if Instant::now() < expiration => v.value.clone(),
                Some(_) => "$-1\r\n".to_owned(),
                None => "$-1\r\n".to_owned(),
            }
        } else {
            "$-1\r\n".to_owned()
        }
    }
}
