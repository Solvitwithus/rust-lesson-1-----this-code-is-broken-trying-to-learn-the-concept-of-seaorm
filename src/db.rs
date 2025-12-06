use sea_orm::{Database, DatabaseConnection, Statement};
use std::path::Path;
use anyhow::Context;

pub async fn init_db_and_migrate() -> anyhow::Result<DatabaseConnection> {
    let db_url = std::env::var("DATABASE_URL").context("DATABASE_URL not set")?;
    // ensure containing folder exists for sqlite file (if using sqlite file path)
    if db_url.starts_with("sqlite://") {
        // extract path after sqlite://
        if let Some(path) = db_url.strip_prefix("sqlite://") {
            if let Some(dir) = Path::new(path).parent() {
                std::fs::create_dir_all(dir).ok();
            }
        }
    }

    let conn = Database::connect(&db_url).await?;
    run_migrations(&conn).await?;
    Ok(conn)
}

async fn run_migrations(conn: &DatabaseConnection) -> anyhow::Result<()> {
    // create suppliers table if not exists
    let sql = r#"
    CREATE TABLE IF NOT EXISTS suppliers (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      name TEXT NOT NULL,
      email TEXT NOT NULL,
      phone1 TEXT NOT NULL,
      phone2 TEXT,
      goods_supplied TEXT,
      nickname TEXT,
      created_at TEXT NOT NULL
    );
    "#;
    conn.execute(Statement::from_string(conn.get_database_backend(), sql.to_owned()))
        .await?;
    Ok(())
}
