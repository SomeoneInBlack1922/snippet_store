pub mod get{
    use std::env::Args;
    use std::process::exit;
    use url::Url;

    use crate::{folder_storage::FolderStorage, operations::get_store_common::{get_arguments, try_get_storage_path_from_env}, storage::Storage, valid_str::ValidStr};
    use crate::constants::GET_USAGE;

    pub fn implementation(args: Args) -> Result<(), String>{
        // Get arguments
        let (name_argument, storage_path) = get_arguments(args, GET_USAGE)?;

        // Branch to different storage implementations depending on storage path provided
        match storage_path {
            // Default to folder storage
            None => {
                let folder_storage = FolderStorage::new()?;
                execute_get_on_storage(&name_argument[..], folder_storage)?;
                return Ok(())
            },
            Some(storage_path) => {
                todo!()
            }
        }


        // let storage_url = Url::parse(&storage_path.unwrap()[..]).unwrap_or_else(|err| {
        // println!("The string '{}' could not be parsed as a Url, reason: ", err.to_string());
        // usage()
        // });
        // let storage_strategy_str = storage_url.scheme();
        // let storage_path_str = storage_url.path();
        // todo!()
    }


    // Finished
    fn execute_get_on_storage(name: &str, storage: impl Storage) -> Result<(), String>{
        let valid_name_str = ValidStr::validate(name)?;
        let snippet =  storage.get(&valid_name_str)?;
        println!("{snippet}");
        return Ok(())
    }

}
pub mod store{
    use std::{env::Args, fmt::format};
    use crate::operations::get_store_common::get_arguments;
    use crate::storage::Storage;
    use crate::valid_str::ValidStr;
    use crate::folder_storage::FolderStorage;
    use crate::constants::STORE_USAGE;
    use std::io::{self, Read};

    pub fn implementation(args: Args) -> Result<(), String>{
        // Get arguments
        let (name_argument, storage_path) = get_arguments(args, STORE_USAGE)?;

        //Read snippet from stdin
        let mut snippet_read_buffer = String::new();
        let mut  stdin = io::stdin();
        let read_result = stdin.read_to_string(&mut snippet_read_buffer);
        if let Err(read_error) = read_result {
            return Err(
                format!("IO error while reading stdin\n{}", read_error.to_string())
            );
        };

        // Branch to different storage implementations depending on storage path provided
        match storage_path {
            // Default to folder storage
            None => {
                let folder_storage = FolderStorage::new()?;
                execute_store_on_storage(&name_argument[..], &snippet_read_buffer, folder_storage)?;
                
                return Ok(())
            },
            Some(storage_path) => {
                todo!()
            }
        }
    }

    // Finished
    fn execute_store_on_storage(name: &str, data: &str, storage: impl Storage) -> Result<(), String>{
        let valid_name_str = ValidStr::validate(name)?;
        storage.store(&valid_name_str, data)?;
        println!("Written {} chars to {}", data.len(), storage.introduce());
        return Ok(())
    }
}
mod get_store_common{
    use std::env::Args;
    use std::env::var;
    use url::Url;

    use crate::constants::STORAGE_URL_ENV_VARIABLE_NAME;
    use crate::storage::Storage;

    /// Returns name and storage operation arguments
    /// returns Err(()) if second argument is not provided
    // Finished
    pub fn get_arguments(mut args: Args, usage: &'static str) -> Result<(String, Option<String>), String>
    {
        let name_argument = match args.next(){
            Some(value) => value,
            None => {
                return Err(format!("No name argument provided\n{}", usage))
            }
        };
        let mut storage_path = try_get_storage_path_from_env();
        storage_path = args.next();
        return Ok((name_argument, storage_path))
    }
    // Finished
    pub fn try_get_storage_path_from_env() -> Option<String>{
        return match var(STORAGE_URL_ENV_VARIABLE_NAME){
            Ok(value) => Some(value),
            Err(_) => None
        };
    }
    // pub fn initiate_storage_from_url(url: Url) -> impl Storage{
    //     todo!()
    // }
}