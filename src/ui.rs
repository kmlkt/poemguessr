use std::sync::Arc;

use crate::problem::Problem;
use maud::{Markup, html};
use poemguessr::poem_database::PoemDatabase;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<PoemDatabase>,
}

pub fn question_page(problem: Problem, answer_submit_url: &str) -> Markup {
    html! {
        p {
            @for line in problem.poem {
                (line)
                br;
            }
        }
        @for author in problem.authors {
            form action=(answer_submit_url) method="post" {
                input type="text" name="author" value=(author) hidden;
                button type="submit" {
                    (author)
                }
            }
        }
    }
}

pub fn answer_page(problem: Problem, user_answer: &str, next_problem_url: &str) -> Markup {
    html! {
        p {
            @for line in problem.poem {
                (line)
                br;
            }
        }
        @for author in problem.authors {
            @let color =if author == problem.right_author {"green"}
                else if author == user_answer {"red"}
                else {"black"};
            form {
                button type="button" style=(format!("color: {color}")) {
                    (author)
                }
            }
        }
        a href=(next_problem_url) {
            "Продолжить"
        }
    }
}

pub fn error_page(status: &str, comment: &str) -> Markup {
    maud::html! {
        html {
            head {
                title { (status) }
            }
            body {
                h1 { (status) }
                p { (comment) }
            }
        }
    }
}
