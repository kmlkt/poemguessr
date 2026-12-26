use crate::{problem::Game, ui};
use axum::{
    Form, Router,
    extract::{Path, State},
    http::{
        StatusCode, Uri,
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

fn page(game: &Game, code: &str, answer: Option<&str>) -> Result<maud::Markup, StatusCode> {
    let problem = game.resolve(code).ok_or(StatusCode::NOT_FOUND)?;
    Ok(ui::page(problem, answer))
}

pub async fn run_server(host: &str, game: Game) -> AppResult<()> {
    let app = Router::new()
        .route(
            "/",
            get(async |State(game): State<Arc<Game>>| {
                game.generate()
                    .map(|question| Redirect::to(&format!("/{}", question.encode())))
                    .ok_or(StatusCode::SERVICE_UNAVAILABLE)
            }),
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
            "/{code}",
            get(
                async |State(game): State<Arc<Game>>, Path(code): Path<String>| {
                    page(&game, &code, None)
                },
            )
            .post(
                async |State(game): State<Arc<Game>>,
                       Path(code): Path<String>,
                       Form(answer): Form<Answer>| {
                    page(&game, &code, Some(&answer.author))
                },
            ),
        )
        .with_state(Arc::new(game))
        .layer(tower_http::trace::TraceLayer::new_for_http());
    axum::serve(tokio::net::TcpListener::bind(host).await?, app).await?;
    Ok(())
}
