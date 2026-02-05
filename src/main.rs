use std::{env::{Args, args, var}, io::ErrorKind, path::PathBuf, process::exit};

use rusqlite::ffi::sqlite3_context;
use url::Url;

use crate::{dummy_storage::DummyStorage, storage::{Storage, StorageStrategie}};

/// Implements folder storage strategy
pub mod folder_storage;
/// Implements SQLite storage strategy
pub mod sqlite_storage;
pub mod storage;
pub mod valid_str;
pub mod operations;
pub mod constants;
mod dummy_storage;


const HELP_STRINGS: [&str; 5] = ["h", "?", "-h", "--help", "help"]; 

fn main(){
    // If an error was raised at any point in program with ? it is funneled upward up to here
    // where it is handled by printing reised error message and exiting with code -1
    let execution_result = main_unhandled();
    if let Err(error_string) = execution_result{
        println!("{error_string}");
        exit(-1);
    }
}

/// Stuff that would normally go to main() goes here so that i can use ? error elevation
/// but still handle error manually at actual main.
/// I can't just return Result<(), String> from main couse i want to exit with non zero
/// return code on any errors
/// I could return an i32 from main and implement Into<i32> for Result<(), String> though
fn main_unhandled() -> Result<(), String>{
    let mut args = args();
    _ = args.next(); //Skip program name. I expect program to be used with absolute paths
    // This argument is supposed to have operation [get, store]
    let first_argument = args.next().unwrap_or_else(|| {usage()});
    // Print help message on demand
    if 
        HELP_STRINGS.contains(&&first_argument[..])
        {
        usage();
    }
    // Branch for each command
    match &first_argument[..]{
        "get" => {return operations::get::implementation(args)},
        "store" => {return operations::store::implementation(args)},
        _ => {
            return Err(format!("{}: No sutch operation", first_argument))
        }
    }
}
fn usage() -> !{
    println!("Store text snippets at a given name and use it later to retrieve the snipper");
    println!("Has two operation modes defined by first parameter:");
    println!("Get mode");
    println!("Program call semantic: program get {{snippet_name}}");
    println!("Attempts to get a snippet stored with given name");
    println!("On sucess snippet content will be written so stdout");
    println!("On f");
    exit(1);
}