use std::sync::Arc;

use axum::http::StatusCode;
use axum::{
    Form, Router,
    extract::{Path, State},
    response::{IntoResponse, Redirect},
    routing::{get, post},
};
use serde::Deserialize;

use crate::{
    problem::Problem,
    ui::{AppState, answer_page, error_page, question_page},
};
use poemguessr::{
    common::{AppError, AppResult},
    poem_database::PoemDatabase,
};

struct ServerError(AppError);
impl From<AppError> for ServerError {
    fn from(err: AppError) -> Self {
        Self(err)
    }
}
impl IntoResponse for ServerError {
    fn into_response(self) -> axum::response::Response {
        tracing::error!(error = ?self.0, "App error");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            error_page("500", "Internal server error"),
        )
            .into_response()
    }
}

const INDEX_URL: &str = "/";
const PROBLEM_URL_TEMPLATE: &str = "/{seed}";

pub fn problem_url(seed: u64) -> String {
    format!("/{seed}")
}

pub fn random_problem_url() -> String {
    problem_url(rand::random())
}

#[derive(Deserialize)]
struct AnswerForm {
    author: String,
}

pub async fn run_server(host: &str, poem_db: PoemDatabase) -> AppResult<()> {
    let state = AppState {
        db: Arc::new(poem_db),
    };
    let app = Router::new()
        .route(INDEX_URL, get(async || Redirect::to(&random_problem_url())))
        .route(
            PROBLEM_URL_TEMPLATE,
            get(
                async |State(AppState { db }), Path(seed)| -> Result<_, ServerError> {
                    Ok(question_page(
                        Problem::from_seed(seed, &db).await?,
                        &problem_url(seed),
                    ))
                },
            ),
        )
        .route(
            PROBLEM_URL_TEMPLATE,
            post(
                async |State(AppState { db }),
                       Path(seed),
                       Form(AnswerForm { author })|
                       -> Result<_, ServerError> {
                    let problem = Problem::from_seed(seed, &db).await?;

                    Ok(answer_page(problem, &author, &random_problem_url()))
                },
            ),
        )
        .with_state(state)
        .layer(tower_http::trace::TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(host).await?;

    axum::serve(listener, app).await?;
    Ok(())
}
