use crate::{problem::Game, ui::page};
use axum::{
    Form, Router,
    extract::{Path, State},
    response::Redirect,
    routing::get,
};
use poemguessr::common::AppResult;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
struct Answer {
    author: String,
}

pub async fn run_server(host: &str, game: Game) -> AppResult<()> {
    let app = Router::new()
        .route(
            "/",
            get(async || Redirect::to(&format!("/{}", rand::random::<u64>()))),
        )
        .route(
            "/{seed}",
            get(
                async |State(game): State<Arc<Game>>, Path(seed): Path<u64>| {
                    page(game.question(seed), None)
                },
            )
            .post(
                async |State(game): State<Arc<Game>>,
                       Path(seed): Path<u64>,
                       Form(answer): Form<Answer>| {
                    page(game.question(seed), Some(&answer.author))
                },
            ),
        )
        .with_state(Arc::new(game))
        .layer(tower_http::trace::TraceLayer::new_for_http());
    axum::serve(tokio::net::TcpListener::bind(host).await?, app).await?;
    Ok(())
}
