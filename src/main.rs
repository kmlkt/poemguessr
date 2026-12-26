use poemguessr::{
    common::AppResult,
    poem_database::{DB, PoemDatabase},
};
use std::{env, fs};
mod problem;
mod server;
mod ui;
#[tokio::main(flavor = "current_thread")]
async fn main() -> AppResult<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let db = PoemDatabase::load(DB)?;
    let config = toml::from_str(&fs::read_to_string("game.toml")?)?;
    let game = problem::Game::new(db, config)?;
    server::run_server(&env::var("HOST")?, game).await
}
