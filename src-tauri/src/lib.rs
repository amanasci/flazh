mod db;

use std::sync::Mutex;
use tauri::{Manager, State};
use rusqlite::Connection;
use db::models::{Flashcard, NewFlashcard, AppSettings, GlobalStats};

struct AppState {
    db_conn: Mutex<Connection>,
}

#[tauri::command]
fn get_due_cards(state: State<'_, AppState>, project: String) -> Result<Vec<Flashcard>, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_due_cards(&conn, &project).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cards_for_project(state: State<'_, AppState>, project: String) -> Result<Vec<Flashcard>, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_cards_for_project(&conn, &project).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_projects(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_projects(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_project(state: State<'_, AppState>, name: String) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::create_project(&conn, &name).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_project(state: State<'_, AppState>, name: String) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::delete_project(&conn, &name).map_err(|e| e.to_string())
}

#[tauri::command]
fn grade_card(state: State<'_, AppState>, id: i64, grade: i64) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::update_card_sm2(&conn, id, grade).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_card(state: State<'_, AppState>, id: i64, question: String, answer: String, tags: Vec<String>) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::update_card(&conn, id, &question, &answer, tags).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_card(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::delete_card(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_card(state: State<'_, AppState>, card: NewFlashcard) -> Result<i64, String> {
    let conn = state.db_conn.lock().unwrap();
    db::add_card(&conn, card).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_next_due_time(state: State<'_, AppState>, project: String) -> Result<Option<i64>, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_next_due_time(&conn, &project).map_err(|e| e.to_string())
}
#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<(), String> {
    let conn = state.db_conn.lock().unwrap();
    db::update_settings(&conn, settings).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_global_stats(state: State<'_, AppState>) -> Result<GlobalStats, String> {
    let conn = state.db_conn.lock().unwrap();
    db::get_global_stats(&conn).map_err(|e| e.to_string())
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let conn = db::init_db(app.handle()).expect("Failed to initialize database");
            
            // Seed a sample card if empty
            let projects = db::get_projects(&conn).unwrap_or_default();
            if projects.is_empty() {
                db::create_project(&conn, "Math").unwrap();
                db::add_card(&conn, NewFlashcard {
                    project: "Math".to_string(),
                    question: "Solve for \\( x \\): $$ ax^2 + bx + c = 0 $$".to_string(),
                    answer: "$$ x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a} $$".to_string(),
                    tags: vec!["math".to_string(), "quadratic".to_string()]
                }).unwrap();
            }

            app.manage(AppState {
                db_conn: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_due_cards, 
            get_cards_for_project,
            get_projects, 
            create_project, 
            delete_project, 
            grade_card, 
            update_card,
            delete_card,
            add_card,
            get_settings,
            update_settings,
            get_global_stats,
            get_next_due_time
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
