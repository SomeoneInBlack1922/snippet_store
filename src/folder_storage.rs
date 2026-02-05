use std::{env::home_dir, fmt::format, fs::{File, create_dir, create_dir_all, remove_file}, io::{self, ErrorKind, Read, Write}, ops::Deref, path::PathBuf};

use crate::{storage::Storage, valid_str::ValidStr};


//name of folder that will be created in home dir
pub static STORAGE_NAME: &'static str = ".snipper_store/";

/// A storage implementation that by default stores each snippet in %%HOME_DIR%%/.snipper_store/ in a file named as a snippet
pub struct FolderStorage{
    storage_path: PathBuf
}

impl FolderStorage{
    //Creates storage or returns an error message
    pub fn new() -> Result<Self, String>{
        let mut storage_path = PathBuf::new();
        let home_dir_path: PathBuf = match home_dir(){
            Some(path) => path,
            None => return Err(format!("Failed to get home directory path"))
        };
        storage_path.push(home_dir_path);
        storage_path.push(STORAGE_NAME);
        
        //Make sure storage directory exists
        let storage_dir_creation_result = create_dir(&storage_path);
        //Return with error message if problems with storage dir's itself
        if let Err(storage_dir_creation_error) = storage_dir_creation_result {
            let storage_dir_creation_error_kind = storage_dir_creation_error.kind();
            // match storage_dir_creation_error_kind {
            //     ErrorKind::NotFound => 
            // }
            if storage_dir_creation_error_kind != io::ErrorKind::AlreadyExists{
                return Err(format!("Failed to acess or create a storage directory in {}. Error kind: {}", storage_path.to_string_lossy(), storage_dir_creation_error_kind))
            }
        }
        Ok(FolderStorage { storage_path })
    }


    //Check if storage location is accessible. Returns Error message if not
    fn check(storage_path: &PathBuf) -> Result<(), String>{
        let mut test_file_path = storage_path.clone();
        test_file_path.push("test_file.test");
        if let Err(file_create_error) = File::create(&test_file_path){
            return Err(format!("Can not create files in storage. Error kind: {}", file_create_error.kind()))
        }
        if let Err(file_remove_error) = remove_file(&test_file_path){
            return Err(format!("Can not remove files in storage. Error kind: {}", file_remove_error.kind()));
        }
        Ok(())
    }
}

impl Storage for FolderStorage{
    fn get(&self, name: &ValidStr) -> Result<String, String> {
        //Opening storage file
        let mut snippet_file_path_buf = PathBuf::from(&self.storage_path);
        snippet_file_path_buf.push(name.deref());
        let snippet_file_result = File::open(snippet_file_path_buf);
        let mut snippet_file = match snippet_file_result {
            Ok(value) => value,
            Err(err) => {
                match err.kind() {
                    ErrorKind::NotFound => {return Err(
                        format!("Snippet with name '{}' not found", name.deref())
                        );
                    },
                    _ => {return Err(
                        format!("Error while opening a storage file\n{}", err.to_string())
                        );
                    }
                }
            }
        };
        //Attempting to read
        let mut return_string_buffer = String::new();
        let data_read_result = snippet_file.read_to_string(&mut return_string_buffer);
        if let Err(read_error) = data_read_result{
            return Err(format!(
                "Error while reading from storage\n{}", read_error.to_string()
            ))
        }
        return Ok(return_string_buffer);
    }
    fn store(&self, name: &ValidStr, data: &str) -> Result<(), String> {
        //Opening storage file
        let mut snippet_file_path_buf = PathBuf::from(&self.storage_path);
        snippet_file_path_buf.push(name.deref());
        let snippet_file_result = File::create(snippet_file_path_buf);
        let mut snippet_file = match snippet_file_result {
            Ok(value) => value,
            Err(err) => {
                return Err(format!(
                    "Error while opening a storage file\n{}", err.to_string()
                ));
            }
        };
        //Attempting to store
        let write_result = snippet_file.write_all(data.as_bytes());
        if let Err(write_error) = write_result {
            return Err(format!(
                "Error while storing data. Data may be stored in an incomlete form\n{}", write_error.to_string()
            ))
        }
        return Ok(());
    }
    fn introduce(&self) -> String {
        return format!(
            "folder storage on {}", self.storage_path.to_str().unwrap_or("PATH_CAN_NOT_BE_DISPLAYED"),
        );
    }
}


pub fn create_storage_dir(storage_path: &PathBuf) -> Result<(), io::Error>{
    create_dir_all(storage_path)
}