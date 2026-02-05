use std::ops::Deref;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, Row, Statement, params};

use crate::storage::Storage;
use crate::valid_str::ValidStr;
pub struct SqliteStorage{
    connection: Connection
}
impl SqliteStorage{
    pub fn new(path: &Path) -> rusqlite::Result<SqliteStorage>{
        let connection = Connection::open(path)?;
        SqliteStorage::create_db(&connection)?;
        return Ok(SqliteStorage{
            connection
        })
    }
    fn create_db(connection: &Connection) -> rusqlite::Result<()>{
        let mut db_create_statement =  connection.prepare(r#"
            CREATE TABLE IF NOT EXISTS snippets(
                name TEXT PRIMARY KEY,
                content TEXT NOT NULL
            ) STRICT
        "#)?;
        _ = db_create_statement.execute(params![])?;
        Ok(())
    }
}

impl Storage for SqliteStorage{
    fn store(&self, name: &ValidStr, data: &str) -> Result<(), String> {
        let insert_statement_result = self.connection.prepare(r#"
            INSERT INTO snippets
            (name, content)
            VALUES
            (?1, ?2)
        "#);
        match insert_statement_result{
            Err(err) => {
                return Err(err.to_string());
            },
            Ok(mut insert_statement) => {
                let insert_result = insert_statement.execute((name.deref(), data));
                if let Err(err) = insert_result{
                    return Err(err.to_string())
                }
                return Ok(());
            }
        }
    }
    fn get(&self, name: &ValidStr) -> Result<String, String> {
        let select_statement_result = self.connection.prepare(r#"
            SELECT content FROM snippets WHERE name=?1    
        "#);
        match select_statement_result {
            Err(err) => {
                return Err(err.to_string());
            },
            Ok(mut select_statement) =>{
                let query_result = select_statement.query(params![name.deref()]);
                match query_result {
                    Err(err) => {
                        return Err(err.to_string());
                    },
                    Ok(mut rows) => {
                        //To mutch optionality in this API, i blame the developers
                        let next_row = rows.next();
                        match next_row {
                            Err(err) => {
                                return Err(err.to_string())
                            },
                            Ok(row_option) => {
                                match row_option {
                                    None => {
                                        return Err(format!("ERROR!: Did not find any snippets with name {}", name.deref()));
                                    },
                                    Some(row) =>{
                                        let snippet_result = row.get::<usize, String>(0);
                                        match snippet_result{
                                            Err(err) => {
                                                return Err(err.to_string())
                                            },
                                            Ok(snippet) => {
                                                return Ok(snippet)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                todo!()
            }
        }
    }
    fn introduce(&self) -> String {
        return format!(
            "sqlite storage on {}", self.connection.path().unwrap_or("PATH_TO_DB_FILE_CAN_NOT_BE_DISPLAYED")
        )
    }
}