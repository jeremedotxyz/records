use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use crate::models::{AppState, Record, CreateRecord};

pub async fn get_records(data: web::Data<AppState>) -> Result<HttpResponse> {
    let conn = data.db.lock().unwrap();
    
    let mut stmt = conn.prepare("SELECT id, artist, album, year, genre, label, format, condition, pressing, price, notes, added FROM records ORDER BY added DESC").unwrap();
    
    let records: Vec<Record> = stmt.query_map([], |row| {
        Ok(Record {
            id: Some(row.get(0)?),
            artist: row.get(1)?,
            album: row.get(2)?,
            year: row.get(3)?,
            genre: row.get(4)?,
            label: row.get(5)?,
            format: row.get(6)?,
            condition: row.get(7)?,
            pressing: row.get(8)?,
            price: row.get(9)?,
            notes: row.get(10)?,
            added: row.get(11)?,
        })
    }).unwrap().filter_map(Result::ok).collect();
    
    Ok(HttpResponse::Ok().json(records))
}

pub async fn create_record(
    data: web::Data<AppState>,
    record: web::Json<CreateRecord>,
) -> Result<HttpResponse> {
    let conn = data.db.lock().unwrap();
    let added = Utc::now().to_rfc3339();
    
    conn.execute(
        "INSERT INTO records (artist, album, year, genre, label, format, condition, pressing, price, notes, added) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        [
            &record.artist,
            &record.album,
            &record.year,
            &record.genre,
            &record.label,
            &record.format,
            &record.condition,
            &record.pressing,
            &record.price.to_string(),
            &record.notes,
            &added,
        ],
    ).unwrap();
    
    let id = conn.last_insert_rowid();
    
    let new_record = Record {
        id: Some(id),
        artist: record.artist.clone(),
        album: record.album.clone(),
        year: record.year.clone(),
        genre: record.genre.clone(),
        label: record.label.clone(),
        format: record.format.clone(),
        condition: record.condition.clone(),
        pressing: record.pressing.clone(),
        price: record.price,
        notes: record.notes.clone(),
        added,
    };
    
    Ok(HttpResponse::Created().json(new_record))
}

pub async fn update_record(
    data: web::Data<AppState>,
    id: web::Path<i64>,
    record: web::Json<CreateRecord>,
) -> Result<HttpResponse> {
    let conn = data.db.lock().unwrap();
    
    conn.execute(
        "UPDATE records SET artist = ?1, album = ?2, year = ?3, genre = ?4, label = ?5, format = ?6, condition = ?7, pressing = ?8, price = ?9, notes = ?10 WHERE id = ?11",
        [
            &record.artist,
            &record.album,
            &record.year,
            &record.genre,
            &record.label,
            &record.format,
            &record.condition,
            &record.pressing,
            &record.price.to_string(),
            &record.notes,
            &id.to_string(),
        ],
    ).unwrap();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Record updated"})))
}

pub async fn delete_record(
    data: web::Data<AppState>,
    id: web::Path<i64>,
) -> Result<HttpResponse> {
    let conn = data.db.lock().unwrap();
    
    conn.execute("DELETE FROM records WHERE id = ?1", [&id.to_string()]).unwrap();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Record deleted"})))
}
