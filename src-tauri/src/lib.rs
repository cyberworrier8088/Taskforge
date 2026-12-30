use rusqlite::{Connection, params};
use serde::Serialize;
use std::{fs, sync::Mutex};
use tauri::{Manager, State};

struct AppState {
    db: Mutex<Connection>,
}

#[derive(Serialize)]
struct Task {
    id: i64,
    title: String,
    due_date: Option<String>,
    completed: bool,
}

fn read_task(connection: &Connection, id: i64) -> rusqlite::Result<Task> {
    connection.query_row(
        "SELECT id, title, due_date, completed FROM tasks WHERE id = ?1",
        [id],
        |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                due_date: row.get(2)?,
                completed: row.get::<_, i64>(3)? != 0,
            })
        },
    )
}

#[tauri::command]
fn list_tasks(state: State<'_, AppState>) -> Result<Vec<Task>, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT id, title, due_date, completed FROM tasks ORDER BY id DESC")
        .map_err(|error| error.to_string())?;

    let rows = statement
        .query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                due_date: row.get(2)?,
                completed: row.get::<_, i64>(3)? != 0,
            })
        })
        .map_err(|error| error.to_string())?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn create_task(
    title: String,
    due_date: Option<String>,
    state: State<'_, AppState>,
) -> Result<Task, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Task name cannot be empty.".to_owned());
    }

    let due_date = due_date.filter(|date| !date.trim().is_empty());
    let connection = state.db.lock().map_err(|error| error.to_string())?;

    connection
        .execute(
            "INSERT INTO tasks (title, due_date) VALUES (?1, ?2)",
            params![title, due_date],
        )
        .map_err(|error| error.to_string())?;

    read_task(&connection, connection.last_insert_rowid()).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_dir)?;

            let connection = Connection::open(app_data_dir.join("taskforge.sqlite3"))?;

            connection.execute_batch(
                "CREATE TABLE IF NOT EXISTS tasks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    due_date TEXT,
                    completed INTEGER NOT NULL DEFAULT 0
                );",
            )?;
            app.manage(AppState {
                db: Mutex::new(connection),
            });

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_tasks, create_task])
        .run(tauri::generate_context!())
        .expect("error while running Taskforge");
}
