use std::collections::HashMap;

use crate::resp::Resp;

pub struct Engine {
    pub variables: HashMap<String, String>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn set_var(&mut self, name: String, resp: String) {
        self.variables.insert(name, resp);
    }

    pub fn get_var(&self, name: &str) -> String {
        if let Some(v) = self.variables.get(name) {
            v.clone()
        } else {
            "$-1\r\n".to_owned()
        }
    }
}
