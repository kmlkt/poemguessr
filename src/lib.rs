pub mod poem_database;

pub mod common {
    pub type AppResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
}
