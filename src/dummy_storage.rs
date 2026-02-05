use std::ops::Deref;

use crate::storage::Storage;
use crate::valid_str::ValidStr;

pub struct DummyStorage;

impl DummyStorage{
    pub fn new() -> Self {
        Self{}
    }
}

impl Storage for DummyStorage{
    fn store(&self, path: &ValidStr, data: &str) -> Result<(), String> {
        return Err(format!(
            "Stored the {}",
            path.deref()
        ));
    }
    fn get(&self, path: &ValidStr) -> Result<String, String> {
        return Err(format!(
            "Got the {}",
            path.deref()
        ));
    }
    fn introduce(&self) -> String {
        return format!("dummy storage");
    }
}