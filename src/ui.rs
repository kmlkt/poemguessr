use crate::problem::Problem;
use maud::{Markup, html};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

pub fn page(q: Problem<'_>, answer: Option<&str>) -> Markup {
    let poem = q.poem;
    let start = q.excerpt.start;
    let first = poem.stanzas.partition_point(|s| s.lines.end <= start);
    html! {
        @for s in poem.stanzas[first..].iter().take_while(|s| s.lines.start < q.excerpt.end) {
            @let lines = start.max(s.lines.start)..q.excerpt.end.min(s.lines.end);
            p {
                @for line in &poem.lines[lines] { (line) br; }
            }
        }
        form method="post" {
            @for author in q.choices {
                @let style = match answer {
                    Some(_) if author == q.answer => "color:green",
                    Some(a) if a == author => "color:red",
                    _ => "",
                };
                div {
                    button name="author" value=(author) style=(style) disabled[answer.is_some()] {
                        (author)
                    }
                }
            }
        }
        @if answer.is_some() {
            @let url = poem.urls[poem.stanzas[first].page].split('#').next().unwrap();
            @let line = utf8_percent_encode(poem.lines[start].trim(), NON_ALPHANUMERIC);
            p {
                (q.answer) " — " (poem.title) " "
                a href={(url) "#:~:text=" (line)} target="_blank" rel="noopener noreferrer" {
                    "Читать полностью"
                }
            }
            a href="/" { "Продолжить" }
        }
    }
}
