// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::Serialize;
use std::path::PathBuf;
use calamine::{open_workbook, Reader, Xlsx};

#[derive(Serialize)]
struct ParseResult {
    data: Vec<Vec<String>>,
    sheet_name: String,
    rows: usize,
    cols: usize,
}

// 1. 定义 greet 命令 (你原有的)
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// 2. 定义 parse_excel_file 命令
#[tauri::command]
fn parse_excel_file(file_path: String, sheet_index: usize) -> Result<ParseResult, String> {
    let path = PathBuf::from(&file_path);
    
    let mut workbook: Xlsx<_> = open_workbook(&path)
        .map_err(|e| format!("无法打开Excel文件: {}", e))?;

    let sheet_names = workbook.sheet_names().to_vec();
    if sheet_index >= sheet_names.len() {
        return Err(format!("工作表索引 {} 超出范围，共有 {} 个工作表", 
            sheet_index, sheet_names.len()));
    }
    
    let sheet_name = sheet_names[sheet_index].clone();

    if let Some(Ok(range)) = workbook.worksheet_range(&sheet_name) {
        let mut data = Vec::new();
        let mut max_cols = 0;
        
        for row in range.rows() {
            let string_row: Vec<String> = row
                .iter()
                .map(|cell| cell.to_string())
                .collect();
            
            max_cols = max_cols.max(string_row.len());
            data.push(string_row);
        }
        
        let rows = data.len();
        
        Ok(ParseResult {
            data,
            sheet_name,
            rows,
            cols: max_cols,
        })
    } else {
        Err("无法读取工作表数据".into())
    }
}

// 3. 定义 parse_excel_buffer 命令 (备选方案)
#[tauri::command]
fn parse_excel_buffer(buffer: Vec<u8>, sheet_index: usize) -> Result<ParseResult, String> {
    use std::io::Cursor;
    
    let cursor = Cursor::new(buffer);
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(cursor)
        .map_err(|e| format!("无法从内存读取Excel: {}", e))?;
    
    let sheet_names = workbook.sheet_names().to_vec();
    if sheet_index >= sheet_names.len() {
        return Err(format!("工作表索引 {} 超出范围", sheet_index));
    }
    
    let sheet_name = sheet_names[sheet_index].clone();

    if let Some(Ok(range)) = workbook.worksheet_range(&sheet_name) {
        let mut data = Vec::new();
        let mut max_cols = 0;
        
        for row in range.rows() {
            let string_row: Vec<String> = row
                .iter()
                .map(|cell| cell.to_string())
                .collect();
            
            max_cols = max_cols.max(string_row.len());
            data.push(string_row);
        }
        
        let rows = data.len();
        
        Ok(ParseResult {
            data,
            sheet_name,
            rows,
            cols: max_cols,
        })
    } else {
        Err("无法读取工作表数据".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // 4. 关键步骤：将所有命令注册到处理器
        .invoke_handler(tauri::generate_handler![
            greet,
            parse_excel_file,      // 新增
            parse_excel_buffer     // 新增
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
