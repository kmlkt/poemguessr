use poemguessr::{common::AppResult, poem_database::load_poem_db};
use server::run_server;
use std::env;

mod problem;
mod server;
mod ui;

#[tokio::main(flavor = "current_thread")]
async fn main() -> AppResult<()> {
    let host = env::var("HOST")?;
    tracing_subscriber::fmt().with_env_filter("trace").init();
    let poem_db = load_poem_db().await?;
    run_server(&host, poem_db).await?;
    Ok(())
}
