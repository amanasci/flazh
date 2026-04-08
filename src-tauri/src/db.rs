pub mod models {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, Clone)]
    pub struct Flashcard {
        pub id: i64,
        pub project: String,
        pub question: String,
        pub answer: String,
        pub tags: Vec<String>,
        pub interval: i64,
        pub ease_factor: f64,
        pub last_reviewed: Option<i64>, // Unix timestamp
        pub next_due: Option<i64>,      // Unix timestamp
    }

    #[derive(Deserialize)]
    pub struct NewFlashcard {
        pub project: String,
        pub question: String,
        pub answer: String,
        pub tags: Vec<String>,
    }
}

use models::{Flashcard, NewFlashcard};
use rusqlite::{params, Connection, Result};
use tauri::Manager;

pub fn init_db(app_handle: &tauri::AppHandle) -> Result<Connection> {
    let app_dir = app_handle.path().app_data_dir().unwrap();
    std::fs::create_dir_all(&app_dir).unwrap();
    let db_path = app_dir.join("flazh.db");
    
    let conn = Connection::open(&db_path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS flashcards (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            question TEXT NOT NULL,
            answer TEXT NOT NULL,
            tags TEXT NOT NULL,
            interval INTEGER NOT NULL DEFAULT 0,
            ease_factor REAL NOT NULL DEFAULT 2.5,
            last_reviewed INTEGER,
            next_due INTEGER
        )",
        [],
    )?;

    // Alter table to add project column if it doesn't exist
    let _ = conn.execute(
        "ALTER TABLE flashcards ADD COLUMN project TEXT NOT NULL DEFAULT 'Default'",
        [],
    );

    // Create projects table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS projects (
            name TEXT PRIMARY KEY
        )",
        [],
    )?;

    // Migrate any existing projects implicitly formed
    conn.execute(
        "INSERT OR IGNORE INTO projects (name) 
         SELECT DISTINCT project FROM flashcards",
        [],
    )?;

    Ok(conn)
}

pub fn add_card(conn: &Connection, card: NewFlashcard) -> Result<i64> {
    let now = chrono::Utc::now().timestamp();
    let tags_json = serde_json::to_string(&card.tags).unwrap();
    conn.execute(
        "INSERT INTO flashcards (project, question, answer, tags, interval, ease_factor, last_reviewed, next_due)
         VALUES (?1, ?2, ?3, ?4, 0, 2.5, NULL, ?5)",
        params![card.project, card.question, card.answer, tags_json, now], // Make it due immediately
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_due_cards(conn: &Connection, project: &str) -> Result<Vec<Flashcard>> {
    let now = chrono::Utc::now().timestamp();
    let mut stmt = conn.prepare(
        "SELECT id, project, question, answer, tags, interval, ease_factor, last_reviewed, next_due
         FROM flashcards
         WHERE project = ?1 AND (next_due IS NULL OR next_due <= ?2)
         ORDER BY next_due ASC"
    )?;

    let iter = stmt.query_map(params![project, now], |row| {
        let tags_str: String = row.get(4)?;
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        
        Ok(Flashcard {
            id: row.get(0)?,
            project: row.get(1)?,
            question: row.get(2)?,
            answer: row.get(3)?,
            tags,
            interval: row.get(5)?,
            ease_factor: row.get(6)?,
            last_reviewed: row.get(7)?,
            next_due: row.get(8)?,
        })
    })?;

    let mut cards = Vec::new();
    for card in iter {
        cards.push(card?);
    }
    Ok(cards)
}

pub fn get_projects(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM projects ORDER BY name ASC")?;
    let mut iter = stmt.query_map([], |row| row.get(0))?;
    let mut projects = Vec::new();
    for p in iter {
        projects.push(p?);
    }
    Ok(projects)
}

pub fn create_project(conn: &Connection, name: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO projects (name) VALUES (?1)",
        params![name],
    )?;
    Ok(())
}

pub fn delete_project(conn: &Connection, name: &str) -> Result<()> {
    conn.execute("DELETE FROM flashcards WHERE project = ?1", params![name])?;
    conn.execute("DELETE FROM projects WHERE name = ?1", params![name])?;
    Ok(())
}

pub fn get_cards_for_project(conn: &Connection, project: &str) -> Result<Vec<Flashcard>> {
    let mut stmt = conn.prepare(
        "SELECT id, project, question, answer, tags, interval, ease_factor, last_reviewed, next_due 
         FROM flashcards
         WHERE project = ?1
         ORDER BY id DESC"
    )?;

    let iter = stmt.query_map(params![project], |row| {
        let tags_str: String = row.get(4)?;
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(Flashcard {
            id: row.get(0)?,
            project: row.get(1)?,
            question: row.get(2)?,
            answer: row.get(3)?,
            tags,
            interval: row.get(5)?,
            ease_factor: row.get(6)?,
            last_reviewed: row.get(7)?,
            next_due: row.get(8)?,
        })
    })?;

    let mut cards = Vec::new();
    for card in iter {
        cards.push(card?);
    }
    Ok(cards)
}

pub fn update_card(conn: &Connection, id: i64, question: &str, answer: &str, tags: Vec<String>) -> Result<()> {
    let tags_json = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "UPDATE flashcards SET question = ?1, answer = ?2, tags = ?3 WHERE id = ?4",
        params![question, answer, tags_json, id],
    )?;
    Ok(())
}

pub fn delete_card(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM flashcards WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn update_card_sm2(conn: &Connection, id: i64, grade: i64) -> Result<()> {
    // Standard basic SM-2: Grade from 0-5 (we will use 1-4 for our UI: Again = 1, Hard = 2, Good = 3, Easy = 4)
    // Map to 0-5: Again(0), Hard(3), Good(4), Easy(5)
    
    let mapped_q = match grade {
        1 => 0.0, // Again
        2 => 3.0, // Hard
        3 => 4.0, // Good
        4 => 5.0, // Easy
        _ => 4.0,
    };

    let mut stmt = conn.prepare("SELECT interval, ease_factor FROM flashcards WHERE id = ?1")?;
    let mut db_interval: i64 = 0;
    let mut db_ease: f64 = 2.5;
    
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        db_interval = row.get(0)?;
        db_ease = row.get(1)?;
    }

    let new_interval;
    let mut new_ease;
    if mapped_q < 3.0 {
        // Failed
        new_interval = 1;
        new_ease = db_ease;
    } else {
        // Passed
        if db_interval == 0 {
            new_interval = 1;
        } else if db_interval == 1 {
            new_interval = 6;
        } else {
            new_interval = (db_interval as f64 * db_ease).round() as i64;
        }
        
        new_ease = db_ease + (0.1 - (5.0 - mapped_q) * (0.08 + (5.0 - mapped_q) * 0.02));
        if new_ease < 1.3 {
            new_ease = 1.3;
        }
    }

    let now = chrono::Utc::now().timestamp();
    // next_due in seconds = now + new_interval * 86400 (seconds in a day)
    // for testing purposes, we can make it shorter if we wanted, but let's stick to days.
    let next_due = now + (new_interval * 86400);

    conn.execute(
        "UPDATE flashcards SET interval = ?1, ease_factor = ?2, last_reviewed = ?3, next_due = ?4 WHERE id = ?5",
        params![new_interval, new_ease, now, next_due, id],
    )?;

    Ok(())
}
