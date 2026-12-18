use std::env;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Var(#[from] env::VarError),

    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[cfg(feature = "parser")]
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),
}

pub type AppResult<T> = Result<T, AppError>;
