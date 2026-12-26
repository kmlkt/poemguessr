use poemguessr::{common::AppResult, poem_database::*};
use reqwest::Client;
use scraper::{Html, Selector};
use serde::Deserialize;
use std::{collections::HashSet, fs, path::Path, sync::LazyLock, time::Duration};

macro_rules! selector {
    ($css:literal) => {{
        static SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse($css).unwrap());
        &*SELECTOR
    }};
}

#[derive(Deserialize)]
struct Config {
    start_id: u16,
    end_id: u16,
    blacklist: Blacklist,
}
#[derive(Deserialize)]
struct Blacklist {
    authors: HashSet<String>,
    poems: HashSet<u16>,
}

fn url(id: u16, page: usize) -> String {
    format!("https://ilibrary.ru/text/{id}/p.{page}/index.html")
}

async fn fetch_poem(
    client: &Client,
    id: u16,
    blocked: &Blacklist,
) -> AppResult<Option<(String, Poem)>> {
    let mut poem = Poem {
        source: Source::ILibrary,
        id,
        ..Poem::default()
    };
    let mut author = String::new();
    loop {
        let page = poem.urls.len();
        let link = url(id, page + 1);
        tokio::time::sleep(Duration::from_millis(200)).await;
        let response = client.get(&link).send().await?;
        let status = response.status();
        if page == 0 && (status == reqwest::StatusCode::NOT_FOUND || status.is_redirection()) {
            return Ok(None);
        }
        if status.is_redirection() {
            return Err(format!("Unexpected redirect: {link}").into());
        }
        let part = PoemPart::parse(&response.error_for_status()?.text().await?);
        if page == 0 {
            let Some(name) = part.author else {
                return Ok(None);
            };
            if blocked.authors.contains(&name) || part.text.is_empty() {
                return Ok(None);
            }
            author = name;
            poem.title = part.title.unwrap_or_else(|| "***".into());
        }
        for stanza in part.text {
            let start = poem.lines.len();
            for line in stanza {
                if line.contains('\n') {
                    eprintln!("Multiline verse: {link}: {line:?}");
                }
                poem.lines.push(line);
            }
            poem.stanzas.push(Stanza {
                lines: start..poem.lines.len(),
                page,
            });
        }
        poem.urls.push(link);
        if !part.next_exists {
            poem.normalize();
            return Ok((!poem.lines.is_empty()).then_some((author, poem)));
        }
    }
}

fn save_db(db: &PoemDatabase) -> AppResult<()> {
    let tmp = "poem_db.json.tmp";
    fs::write(tmp, serde_json::to_vec(db)?)?;
    fs::rename(tmp, DB)?;
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> AppResult<()> {
    let config = fs::read_to_string("parser.toml")?;
    let Config {
        start_id,
        end_id,
        blacklist,
    } = toml::from_str(&config)?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut db: PoemDatabase = match args.as_slice() {
        [arg] if arg == "--force" => PoemDatabase::default(),
        [] if Path::new(DB).try_exists()? => PoemDatabase::load(DB)?,
        [] => PoemDatabase::default(),
        _ => return Err("Usage: parser [--force]".into()),
    };
    db.authors.retain(|a| !blacklist.authors.contains(&a.name));

    db.authors.retain_mut(|a| {
        a.poems.retain_mut(|p| {
            p.normalize();
            !p.lines.is_empty()
                && !p.urls.is_empty()
                && !(p.source == Source::ILibrary && blacklist.poems.contains(&p.id))
        });
        !a.poems.is_empty()
    });
    let existing: HashSet<_> = db
        .authors
        .iter()
        .flat_map(|a| &a.poems)
        .map(|p| (p.source, p.id))
        .collect();
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Poemguessr")
        .timeout(Duration::from_secs(15))
        .build()?;
    let mut errors = 0;
    for id in start_id..=end_id {
        if id % 100 == 0 {
            eprintln!("ID {id}/{end_id}");
            save_db(&db)?
        }
        if blacklist.poems.contains(&id) || existing.contains(&(Source::ILibrary, id)) {
            continue;
        }
        match fetch_poem(&client, id, &blacklist).await {
            Ok(Some((name, poem))) => {
                if let Some(author) = db.authors.iter_mut().find(|a| a.name == name) {
                    author.poems.push(poem)
                } else {
                    db.authors.push(Author {
                        name,
                        poems: vec![poem],
                    })
                }
            }
            Ok(None) => {}
            Err(err) => {
                errors += 1;
                eprintln!("{id}: {err}");
            }
        }
    }
    save_db(&db)?;
    let count: usize = db.authors.iter().map(|a| a.poems.len()).sum();
    eprintln!("Saved {count} poems to {DB}. Skipped due to errors: {errors}");
    Ok(())
}

struct PoemPart {
    title: Option<String>,
    author: Option<String>,
    text: Vec<Vec<String>>,
    next_exists: bool,
}

impl PoemPart {
    fn parse(html: &str) -> PoemPart {
        let document = Html::parse_document(html);
        let metadata = |selector: &Selector| {
            document
                .select(selector)
                .next()
                .map(|element| element.text().collect::<String>().trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        let title = metadata(selector!(".title"));
        let author = metadata(selector!(".author"));
        let text = document
            .select(selector!("#text > #pmt1 z"))
            .map(|stanza| {
                stanza
                    .select(selector!("v"))
                    .filter(|line| line.select(selector!("v")).next().is_none())
                    .map(|line| {
                        let mut text = line.text().collect::<String>();
                        text.truncate(text.trim_end().len());
                        text
                    })
                    .filter(|line| !line.is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|stanza| !stanza.is_empty())
            .collect();
        let next_exists = document.select(selector!("a.je[href]")).next().is_some();

        PoemPart {
            title,
            author,
            text,
            next_exists,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_selector_at_call_site() {
        let get = || selector!("v");
        assert!(std::ptr::eq(get(), get()));
    }

    #[test]
    fn parses_verse_and_navigation() {
        let part = PoemPart::parse(
            r#"
            <div class="author"> Автор </div><div class="title"> Название </div>
            <div id="text"><div id="pmt1">
                <z><v>Строка <i>один</i></v><v> </v></z><z></z>
                <z><v>Вторая</v></z>
            </div></div><a class="navlink je" href="/next">Дальше</a>"#,
        );
        assert_eq!(part.author.as_deref(), Some("Автор"));
        assert_eq!(part.title.as_deref(), Some("Название"));
        assert_eq!(part.text, [["Строка один"], ["Вторая"]]);
        assert!(part.next_exists);
    }

    #[test]
    fn skips_verse_wrappers_and_trims_trailing_whitespace() {
        let part = PoemPart::parse(
            "<div id='text'><div id='pmt1'><z><v><v>Первая\n</v>\n\
             <v>Вторая <i>строка</i>&nbsp;</v></v></z></div></div>",
        );
        assert_eq!(part.text, [["Первая", "Вторая строка"]]);
    }

    #[test]
    fn keeps_internal_line_breaks_for_diagnostics() {
        let part = PoemPart::parse(
            "<div id='text'><div id='pmt1'><z><v>Первая\nВторая\n</v></z></div></div>",
        );
        assert_eq!(part.text, [["Первая\nВторая"]]);
    }

    #[test]
    fn strips_line_numbers_and_keeps_digits_inside_verse() {
        let part = PoemPart::parse(
            r#"<div id="text"><div id="pmt1"><z>
                <v>  <sup>12</sup>&nbsp;Первая строка</v>
                <v>13Вторая строка</v>
                <v>В 1825 году</v>
                <v>14 </v>
            </z></div></div>"#,
        );
        let mut poem = Poem {
            lines: part.text.into_iter().flatten().collect(),
            ..Poem::default()
        };
        poem.normalize();
        assert_eq!(
            poem.lines,
            ["Первая строка", "Вторая строка", "В 1825 году", ""]
        );
    }

    #[test]
    fn notes_can_precede_more_verse() {
        let p = PoemPart::parse(r#"<div id="text">Notes</div><a class="je" href="/next"></a>"#);
        assert!(p.text.is_empty() && p.next_exists);
    }

    #[test]
    fn ignores_non_verse_and_inactive_navigation() {
        let part = PoemPart::parse(r#"<z><v>Other</v></z><span class="je"></span>"#);
        assert!(part.text.is_empty());
        assert!(!part.next_exists);
    }
}
