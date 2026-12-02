use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::sync::Mutex;
use tauri::{Manager, State};
type Db = Mutex<Connection>;
const SAMPLE: &str = include_str!("../../extensions/create-event.json");
fn install(db: &Connection, raw: &str) -> Result<(), String> {
    let m: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
    if m["version"] != 1 {
        return Err("Unsupported manifest version; use version 1".into());
    }
    if m["action"] != "draft-event" || m["context"] != "message" {
        return Err("Expected message context and draft-event action".into());
    }
    let id = m["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Missing action ID")?;
    let label = m["label"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Missing action label")?;
    db.execute(
        "INSERT OR REPLACE INTO plugins VALUES(?,?,1)",
        params![id, label],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
fn init(db: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    let tx = db.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY,folder TEXT,sender TEXT,subject TEXT,body TEXT); CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY,source INTEGER UNIQUE,title TEXT,day TEXT,start INT,finish INT,place TEXT);CREATE TABLE IF NOT EXISTS plugins(id TEXT PRIMARY KEY,label TEXT,enabled INT);CREATE TABLE IF NOT EXISTS prefs(id INTEGER PRIMARY KEY,value TEXT);")?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS suggestions(message INTEGER PRIMARY KEY,day TEXT,start INT,finish INT,place TEXT); INSERT OR IGNORE INTO suggestions VALUES(1,'2026-12-03',840,900,'Studio B');")?;
    if tx.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))? == 0 {
        let senders = [
            "Mara Chen",
            "Elliot Park",
            "Field Notes",
            "Nadia Ellis",
            "Jun Sato",
            "Accounts",
        ];
        let titles = [
            "Studio walkthrough",
            "Updated floor plan",
            "The December edition",
            "Friday lunch",
            "Photos from the site",
            "November receipt",
        ];
        let mut stmt = tx.prepare("INSERT INTO messages VALUES(?,?,?,?,?)")?;
        for id in 1..=10000 {
            let i = (id - 1) % 6;
            let title = if id <= 6 {
                titles[i].to_owned()
            } else {
                format!("{} · {}", titles[i], id)
            };
            let body = match id {
                1 => {
                    "Hi Wayne,\n\nCan we walk through the studio on Thursday, 3 December, from 2 to 3 pm? Meet me at Studio B.\n\nThanks,\nMara"
                }
                3 => {
                    "<h2>The December edition</h2><p>A field guide to our winter studio.</p><img alt='Studio colour study' src='data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%22240%22 height=%2280%22%3E%3Crect width=%22240%22 height=%2280%22 fill=%22%232a9d8f%22/%3E%3C/svg%3E'>"
                }
                _ => "Hi Wayne,\n\nHere are the notes from our studio. Let me know what you think.",
            };
            stmt.execute(params![
                id as i64,
                if id % 10 == 0 { "Archive" } else { "Inbox" },
                senders[i],
                title,
                body
            ])?;
        }
        drop(stmt);
        for d in 0..5 {
            for (title, s, e) in [
                ("Design review", 600, 660),
                ("Lunch", 720, 780),
                ("Focus time", 810, 930),
            ] {
                tx.execute("INSERT INTO events(source,title,day,start,finish,place) VALUES(NULL,?,?,?,?, '')",params![title,["2026-11-30","2026-12-01","2026-12-02","2026-12-03","2026-12-04"][d],s,e])?;
            }
        }
        tx.execute_batch("INSERT INTO events VALUES(NULL,NULL,'Studio week','2026-11-30',-1,-1,''); INSERT INTO events VALUES(NULL,NULL,'Team sync','2026-12-02',630,690,'');")?;
        install(&tx, SAMPLE)?;
    }
    tx.commit()?;
    Ok(())
}
#[tauri::command]
fn mailbox(
    db: State<Db>,
    folder: String,
    query: String,
    offset: i64,
) -> Result<Vec<Value>, String> {
    let db = db.lock().unwrap();
    let mut s=db.prepare("SELECT id,sender,subject FROM messages WHERE folder=? AND instr(lower(sender||' '||subject),lower(?))>0 ORDER BY id LIMIT 50 OFFSET ?").map_err(err)?;
    s.query_map(params![folder,query,offset],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"sender":r.get::<_,String>(1)?,"subject":r.get::<_,String>(2)?}))).map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}
#[tauri::command]
fn body(db: State<Db>, id: i64) -> Result<Value, String> {
    db.lock().unwrap().query_row("SELECT body,day,start,finish,place FROM messages LEFT JOIN suggestions ON messages.id=suggestions.message WHERE messages.id=?", [id], |r| {
 let day:Option<String>=r.get(1)?;
 let suggestion=if let Some(day)=day {json!({"day":day,"start":r.get::<_,i64>(2)?,"finish":r.get::<_,i64>(3)?,"place":r.get::<_,String>(4)?})} else {Value::Null};
 Ok(json!({"text":r.get::<_,String>(0)?,"suggestion":suggestion}))
 }).map_err(err)
}
#[tauri::command]
fn snapshot(db: State<Db>) -> Result<Value, String> {
    let db = db.lock().unwrap();
    let mut s=db.prepare("SELECT json_object('id',id,'source',source,'title',title,'day',day,'start',start,'finish',finish,'place',place) FROM events").map_err(err)?;
    let events = s
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut s = db
        .prepare("SELECT id,label,enabled FROM plugins ORDER BY id")
        .map_err(err)?;
    let plugins=s.query_map([],|r|Ok(json!({"id":r.get::<_,String>(0)?,"label":r.get::<_,String>(1)?,"enabled":r.get::<_,bool>(2)?}))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    Ok(
        json!({"events":events.into_iter().map(|s|serde_json::from_str::<Value>(&s).unwrap()).collect::<Vec<_>>(),"plugins":plugins,"prefs":db.query_row("SELECT value FROM prefs WHERE id=1",[],|r|r.get::<_,String>(0)).unwrap_or_default()}),
    )
}
#[derive(serde::Deserialize)]
struct Event {
    id: Option<i64>,
    source: Option<i64>,
    title: String,
    day: String,
    start: i64,
    finish: i64,
    place: String,
}
#[tauri::command]
fn save(db: State<Db>, event: Event) -> Result<i64, String> {
    let e = event;
    if e.title.trim().is_empty()
        || e.day.len() != 10
        || !(e.start == -1 && e.finish == -1
            || e.start >= 0 && e.finish > e.start && e.finish <= 1440)
    {
        return Err("Check the title, date and event times".into());
    }
    db.lock().unwrap().query_row("INSERT INTO events VALUES(?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title, day=excluded.day,start=excluded.start,finish=excluded.finish,place=excluded.place ON CONFLICT(source) DO UPDATE SET source=excluded.source RETURNING id",params![e.id,e.source,e.title,e.day,e.start,e.finish,e.place],|r|r.get(0)).map_err(err)
}
#[tauri::command]
fn plugin(db: State<Db>, operation: String, value: String) -> Result<(), String> {
    let db = db.lock().unwrap();
    match operation.as_str() {
        "install" => install(&db, &value),
        "toggle" | "remove" => db
            .execute(
                if operation == "toggle" {
                    "UPDATE plugins SET enabled=NOT enabled WHERE id=?"
                } else {
                    "DELETE FROM plugins WHERE id=?"
                },
                [value],
            )
            .map(|_| ())
            .map_err(err),
        _ => Err("Unknown plugin operation".into()),
    }
}
#[tauri::command]
fn preferences(db: State<Db>, value: String) -> Result<(), String> {
    db.lock()
        .unwrap()
        .execute("INSERT OR REPLACE INTO prefs VALUES(1,?)", [value])
        .map(|_| ())
        .map_err(err)
}
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = std::env::var_os("LETTERWICK_FIXTURE_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or(app.path().app_data_dir()?);
            std::fs::create_dir_all(&dir)?;
            let mut db = Connection::open(dir.join("letterwick.sqlite"))?;
            init(&mut db)?;
            app.manage(Mutex::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            mailbox,
            body,
            snapshot,
            save,
            plugin,
            preferences
        ])
        .run(tauri::generate_context!())
        .expect("Letterwick runtime failed");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixture_survives_restart() {
        let mut db = Connection::open_in_memory().unwrap();
        init(&mut db).unwrap();
        db.execute("DELETE FROM plugins", []).unwrap();
        init(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            10000
        );
        assert!(install(&db, r#"{"version":2}"#).is_err());
        assert!(install(&db, r#"{"version":1,"action":"other"}"#).is_err());
        assert_eq!(
            db.query_row("SELECT count(*) FROM plugins", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
