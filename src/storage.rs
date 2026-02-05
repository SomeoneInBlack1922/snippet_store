use crate::valid_str::ValidStr;

///Defines operations that storage strategies will implement
pub trait Storage{
    /// Stores passed `data` at `id`
    fn store(&self, name: &ValidStr, data: &str) -> Result<(), String>;
    /// Retrieves snippet stored at `id`
    fn get(&self, name: &ValidStr) -> Result<String, String>;
    /// Return a text string with information about storage
    /// Program will use it to tell use what storage is in use
    fn introduce(&self) -> String;
}
pub enum StorageStrategie{
    Sqlite,
    File
}
impl StorageStrategie{
    pub fn try_from_str(value: &str) -> Option<Self> {
        match value {
            "sqlite" => Some(StorageStrategie::Sqlite),
            "file" => Some(StorageStrategie::File),
            _ => None
        }
    }
}