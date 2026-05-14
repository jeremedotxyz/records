# Vinyl Collection Tracker

A full-stack Rust web application for tracking your vinyl record collection.

## Features

- Track records: artist, album, year, genre, label, format, condition, pressing, price, notes
- Search and filter by any field
- Sort by artist, album, year, or date added
- Statistics dashboard with genre/decade breakdowns and top artists
- RESTful API built with Actix-web
- SQLite database for persistent storage
- Modern React frontend

## Tech Stack

**Backend:**
- Rust with Actix-web framework
- SQLite database (rusqlite)
- Serde for JSON serialization
- Chrono for timestamps

**Frontend:**
- React 18 (loaded from CDN)
- Modern ES6+ JavaScript
- Responsive design

## Prerequisites

- Rust (1.70 or later)
- Cargo

## Installation

1. **Install Rust** (if not already installed):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **Clone or extract this project**

3. **Build and run:**
```bash
cargo build --release
cargo run --release
```

The server will start on `http://localhost:8080`

## Usage

Open your browser and navigate to:
```
http://localhost:8080
```

### API Endpoints

- `GET /api/records` - Get all records
- `POST /api/records` - Create new record
- `PUT /api/records/{id}` - Update record
- `DELETE /api/records/{id}` - Delete record

## Development

Run in development mode with hot reload:
```bash
cargo watch -x run
```

## Database

Records are stored in `vinyl.db` SQLite database file in the project root. The database is created automatically on first run.

## Project Structure

```
vinyl-tracker/
├── Cargo.toml          # Rust dependencies
├── src/
│   ├── main.rs         # Server setup and routes
│   ├── models.rs       # Data structures
│   └── handlers.rs     # API endpoint handlers
├── static/
│   └── index.html      # Frontend application
└── README.md           # This file
```

## Building for Production

```bash
cargo build --release
```

The optimized binary will be in `target/release/vinyl-tracker`

Run in production:
```bash
./target/release/vinyl-tracker
```

## Environment Variables

- `RUST_LOG` - Set log level (default: info)
  ```bash
  RUST_LOG=debug cargo run
  ```

## License

MIT
