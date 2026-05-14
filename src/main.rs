use actix_web::{web, App, HttpResponse, HttpServer, Result};
use actix_files::Files;
use actix_cors::Cors;
use rusqlite::Connection;
use std::sync::Mutex;

mod models;
mod handlers;

use models::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    // Initialize database
    let conn = Connection::open("vinyl.db").expect("Failed to open database");
    conn.execute(
        "CREATE TABLE IF NOT EXISTS records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            artist TEXT NOT NULL,
            album TEXT NOT NULL,
            year TEXT NOT NULL,
            genre TEXT NOT NULL,
            label TEXT NOT NULL,
            format TEXT NOT NULL,
            condition TEXT NOT NULL,
            pressing TEXT NOT NULL,
            price REAL NOT NULL,
            notes TEXT NOT NULL,
            added TEXT NOT NULL
        )",
        [],
    ).expect("Failed to create table");

    let data = web::Data::new(AppState {
        db: Mutex::new(conn),
    });

    println!("🎵 Vinyl Tracker running at http://localhost:8080");

    HttpServer::new(move || {
        let cors = Cors::permissive();
        
        App::new()
            .wrap(cors)
            .app_data(data.clone())
            .service(
                web::scope("/api")
                    .route("/records", web::get().to(handlers::get_records))
                    .route("/records", web::post().to(handlers::create_record))
                    .route("/records/{id}", web::put().to(handlers::update_record))
                    .route("/records/{id}", web::delete().to(handlers::delete_record))
            )
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
