use mysql::*;
use mysql::prelude::*;
use serde::{Deserialize, Serialize};
use lazy_static::lazy_static;
use std::sync::Mutex;

// 配置你的数据库名
const DB_NAME: &str = "zhxx_six_mes";   // TODO：修改为你的数据库名

struct Database {
    pool: Option<Pool>,
}

impl Database {
    fn new() -> Self {
        Database { pool: None }
    }

    fn connect(&mut self) -> Result<(), String> {
        let url = "mysql://root:zhMes%40123@10.200.214.164:3306";

        let pool = Pool::new(url)
            .map_err(|e| format!("连接数据库失败: {}", e))?;

        self.pool = Some(pool);
        Ok(())
    }

    fn get_conn(&self) -> Result<PooledConn, String> {
        self.pool
            .as_ref()
            .ok_or("数据库未连接".to_string())?
            .get_conn()
            .map_err(|e| e.to_string())
    }
}

lazy_static! {
    static ref DATABASE: Mutex<Database> = Mutex::new(Database::new());
}

#[derive(Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
}

#[tauri::command]
fn connect_database() -> Result<String, String> {
    let mut db = DATABASE.lock().unwrap();
    db.connect()?;
    Ok("数据库连接成功".into())
}

#[tauri::command]
fn test_database_connection() -> Result<bool, String> {
    let db = DATABASE.lock().unwrap();
    let mut conn = db.get_conn()?;
    conn.query_drop("SELECT 1").map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn get_all_tables() -> Result<Vec<TableInfo>, String> {
    let db = DATABASE.lock().unwrap();
    let mut conn = db.get_conn()?;

    let sql = format!(
        "SELECT table_name FROM information_schema.tables 
         WHERE table_schema = '{}' ORDER BY table_name",
        DB_NAME
    );

    let rows: Vec<String> = conn.query(sql).map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|name| TableInfo { name }).collect())
}

#[tauri::command]
fn get_columns_by_table(table_name: String) -> Result<Vec<ColumnInfo>, String> {
    let db = DATABASE.lock().unwrap();
    let mut conn = db.get_conn()?;

    let sql = format!(
        "SELECT column_name, data_type
         FROM information_schema.columns
         WHERE table_schema = '{}' AND table_name = '{}'
         ORDER BY ordinal_position",
        DB_NAME, table_name
    );

    let result: Vec<(String, String)> =
        conn.query(sql).map_err(|e| e.to_string())?;

    Ok(result
        .into_iter()
        .map(|(name, data_type)| ColumnInfo { name, data_type })
        .collect())
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            connect_database,
            test_database_connection,
            get_all_tables,
            get_columns_by_table
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri");
}
