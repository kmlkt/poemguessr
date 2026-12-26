use crate::{problem::Game, ui};
use axum::{
    Form, Router,
    extract::{Path, State},
    http::{
        Uri,
        header::{CACHE_CONTROL, CONTENT_TYPE},
    },
    response::Redirect,
    routing::get,
};
use poemguessr::common::AppResult;
use serde::Deserialize;
use std::sync::Arc;

const CACHE_ONE_YEAR: &str = "public, max-age=31536000, immutable";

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
            "/style.css",
            get(async |uri: Uri| {
                let cache = if uri.query() == Some(ui::CSS_QUERY.as_str()) {
                    CACHE_ONE_YEAR
                } else {
                    "no-cache"
                };
                (
                    [
                        (CONTENT_TYPE, "text/css; charset=utf-8"),
                        (CACHE_CONTROL, cache),
                    ],
                    ui::CSS.as_str(),
                )
            }),
        )
        .route(
            "/fonts/cormorant-garamond.woff2",
            get(async || {
                (
                    [
                        (CONTENT_TYPE, "font/woff2"),
                        (CACHE_CONTROL, CACHE_ONE_YEAR),
                    ],
                    include_bytes!("ui/fonts/cormorant-garamond.woff2"),
                )
            }),
        )
        .route(
            "/{seed}",
            get(
                async |State(game): State<Arc<Game>>, Path(seed): Path<u64>| {
                    ui::page(game.question(seed), None)
                },
            )
            .post(
                async |State(game): State<Arc<Game>>,
                       Path(seed): Path<u64>,
                       Form(answer): Form<Answer>| {
                    ui::page(game.question(seed), Some(&answer.author))
                },
            ),
        )
        .with_state(Arc::new(game))
        .layer(tower_http::trace::TraceLayer::new_for_http());
    axum::serve(tokio::net::TcpListener::bind(host).await?, app).await?;
    Ok(())
}
