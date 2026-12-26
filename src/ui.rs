use crate::problem::Problem;
use encre_css::{Config, Preflight};
use maud::{DOCTYPE, Markup, html};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use std::{
    hash::{DefaultHasher, Hasher},
    sync::LazyLock,
};

pub static CSS: LazyLock<String> = LazyLock::new(|| {
    let mut config = Config::default();
    config.preflight =
        Preflight::new_full().font_family_sans("'Cormorant Garamond', Georgia, serif");
    for (name, color) in [
        ("paper", "#FCFAF6"),
        ("ink", "#29251F"),
        ("choice", "#F5E6C8"),
        ("correct", "#D6E4CF"),
        ("wrong", "#EFD0CB"),
        ("accent", "#375846"),
    ] {
        config.theme.colors.add(name, color);
    }

    let mut css = encre_css::generate([include_str!("ui.rs")], &config);
    css.push_str(
        r#"
@font-face {
  font-family: 'Cormorant Garamond';
  font-weight: 300 700;
  font-display: swap;
  src: url('/fonts/cormorant-garamond.woff2') format('woff2');
}
"#,
    );
    css
});

pub static CSS_QUERY: LazyLock<String> = LazyLock::new(|| {
    let mut hash = DefaultHasher::new();
    hash.write(CSS.as_bytes());
    format!("v={:016x}", hash.finish())
});

pub fn page(q: Problem<'_>, answer: Option<&str>) -> Markup {
    html! {
        (DOCTYPE)
        html lang="ru" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "PoemGuessr" }
                link rel="stylesheet" href={"/style.css?" (CSS_QUERY.as_str())};
            }
            body class="bg-paper text-ink text-[24px] leading-[29px] [overflow-wrap:anywhere]" {
                main class="mx-auto flex h-dvh max-w-[480px] flex-col px-5 pt-3" {
                    (excerpt(&q, answer.is_some()))
                    (choices(&q, answer))
                }
            }
        }
    }
}

fn excerpt(q: &Problem<'_>, answered: bool) -> Markup {
    let poem = q.poem;
    let start = q.excerpt.start;
    let first = poem.stanzas.partition_point(|s| s.lines.end <= start);
    html! {
        article class="min-h-[3lh] overflow-y-auto" {
            div class="flex flex-col gap-2" {
                @for s in poem.stanzas[first..].iter().take_while(|s| s.lines.start < q.excerpt.end) {
                    @let lines = start.max(s.lines.start)..q.excerpt.end.min(s.lines.end);
                    p {
                        @for line in &poem.lines[lines] { (line) br; }
                    }
                }
            }
            footer {
                @if answered {
                    (source(q, first))
                }
            }
        }
    }
}

fn source(q: &Problem<'_>, first: usize) -> Markup {
    let poem = q.poem;
    let url = poem.urls[poem.stanzas[first].page]
        .split('#')
        .next()
        .unwrap();
    let line = utf8_percent_encode(poem.lines[q.excerpt.start].trim(), NON_ALPHANUMERIC);
    html! {
        a href={(url) "#:~:text=" (line)} target="_blank" rel="noopener noreferrer"
            class="text-accent font-bold" {
            span class="underline decoration-[1.2px] underline-offset-[3px] [text-decoration-skip-ink:none]" {
                (q.answer) " «" (poem.title) "»"
            }
            span aria-hidden="true" { "\u{2060}↗" }
        }
    }
}

fn choices(q: &Problem<'_>, answer: Option<&str>) -> Markup {
    const CONTROL: &str = "flex w-full min-h-[40px] items-center justify-center rounded-[10px] px-2 pb-px text-center";
    html! {
        form method="post" aria-label="Угадайте автора стихотворения" class="mt-auto flex shrink-0 flex-col gap-3 pb-7" {
            @for author in q.choices {
                @let selected = answer == Some(author);
                @let correct = answer.is_some() && author == q.answer;
                @let color = if correct { "bg-correct" } else if selected { "bg-wrong" } else { "bg-choice" };
                button name="author" value=(author) disabled[answer.is_some()]
                    class={(CONTROL) " " (color) " border-2 disabled:opacity-100 "
                        @if selected { "border-ink" } @else { "border-transparent" }} {
                    (author)
                    @if selected || correct {
                        span class="sr-only" {
                            @if selected { ", ваш выбор" }
                            @if correct { ", правильный ответ" } @else { ", неверный ответ" }
                        }
                    }
                }
            }
            div class="min-h-[40px]" {
                @if answer.is_some() {
                    a href="/" class={(CONTROL) " bg-accent text-white font-medium"} { "Ещё стих →" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use poemguessr::poem_database::{Poem, Stanza};

    #[test]
    fn source_is_on_first_displayed_page_only_after_answer() {
        let poem = Poem {
            urls: vec![
                "https://example.org/a".into(),
                "https://example.org/b".into(),
            ],
            lines: (0..4).chain(0..4).map(|i| format!("line {i}")).collect(),
            stanzas: vec![
                Stanza {
                    lines: 0..4,
                    page: 0,
                },
                Stanza {
                    lines: 4..8,
                    page: 1,
                },
            ],
            ..Default::default()
        };
        let render = |answer| {
            page(
                Problem {
                    answer: "A",
                    choices: ["A", "B", "C", "D"],
                    poem: &poem,
                    excerpt: 5..8,
                },
                answer,
            )
            .into_string()
        };
        let question = render(None);
        assert!(!question.contains("example.org"));
        assert!(!question.contains("Ещё стих"));
        assert_eq!(question.matches("bg-choice").count(), 4);

        let correct = render(Some("A"));
        assert!(correct.contains("https://example.org/b#:~:text=line%201"));
        assert!(correct.contains("Ещё стих"));
        assert_eq!(correct.matches("bg-correct").count(), 1);
        assert!(!correct.contains("bg-wrong"));

        let wrong = render(Some("B"));
        assert_eq!(wrong.matches("bg-wrong").count(), 1);
        assert_eq!(wrong.matches("bg-correct").count(), 1);
        assert_eq!(wrong.matches("bg-choice").count(), 2);
        assert_eq!(wrong.matches(" disabled ").count(), 4);
    }
}
