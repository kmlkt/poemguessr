use poemguessr::{
    common::{AppError, AppResult},
    poem_database::{load_poem_db, save_poem, save_poem_db},
};
use scraper::{Html, Selector};
use std::{collections::HashSet, sync::LazyLock, time::Duration};

macro_rules! selector {
    ($css:literal) => {{
        static SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse($css).unwrap());
        &*SELECTOR
    }};
}

async fn fetch_html(client: &reqwest::Client, url: &str) -> AppResult<String> {
    Ok(client
        .get(url)
        .header(reqwest::header::USER_AGENT, "Poemguessr")
        .timeout(Duration::from_secs(10))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?)
}

struct Poem {
    title: String,
    author: String,
    text: Vec<Vec<String>>,
}

impl Poem {
    async fn fetch(id: i32, client: &reqwest::Client) -> AppResult<Option<Poem>> {
        let mut parts = Vec::new();
        for part_id in 1..=10_000 {
            let part = PoemPart::fetch(client, id, part_id).await?;
            if part.text.is_empty() {
                if part_id == 1 {
                    return Ok(None);
                }
                return Err(
                    std::io::Error::other(format!("Missing verse on page {part_id}")).into(),
                );
            }
            let done = !part.next_exists;
            parts.push(part);
            if done {
                return Ok(Some(Self::combine(parts)));
            }
        }
        Err(std::io::Error::other("Pagination limit exceeded").into())
    }

    fn combine(parts: Vec<PoemPart>) -> Poem {
        let title = parts
            .iter()
            .find_map(|x| x.title.as_ref())
            .cloned()
            .unwrap_or_else(|| "***".into());
        let author = parts
            .iter()
            .find_map(|x| x.author.as_ref())
            .cloned()
            .unwrap_or_else(|| "noname".into());
        let text = parts.into_iter().flat_map(|x| x.text).collect();
        Poem {
            title,
            author,
            text,
        }
    }
}

struct PoemPart {
    title: Option<String>,
    author: Option<String>,
    text: Vec<Vec<String>>,
    next_exists: bool,
}

impl PoemPart {
    async fn fetch(client: &reqwest::Client, id: i32, part_id: i32) -> AppResult<PoemPart> {
        println!("{id} {part_id}");
        Ok(PoemPart::parse(
            &fetch_html(
                client,
                &format!("https://ilibrary.ru/text/{id}/p.{part_id}/index.html"),
            )
            .await?,
        ))
    }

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
                    .map(|line| line.text().collect::<String>())
                    .filter(|line| !line.trim().is_empty())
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

#[tokio::main(flavor = "current_thread")]
async fn main() -> AppResult<()> {
    let mut poem_db = match load_poem_db().await {
        Ok(db) => db,
        Err(AppError::IO(err)) if err.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(err) => return Err(err),
    };
    let existing: HashSet<_> = poem_db.values().flatten().map(|(id, _)| *id).collect();
    let client = reqwest::Client::new();
    for poem_id in 1694..10000 {
        if existing.contains(&poem_id) {
            continue;
        }
        if tokio::fs::try_exists(format!("poem_db/{poem_id}")).await? {
            eprintln!("Skipping poem_db/{poem_id}: directory exists without an index entry");
            continue;
        }
        match Poem::fetch(poem_id, &client).await {
            Ok(Some(Poem {
                title,
                author,
                text,
            })) => {
                save_poem(poem_id, &text).await?;
                poem_db.entry(author).or_default().push((poem_id, title));
                save_poem_db(&poem_db).await?;
            }
            Ok(None) => {}
            Err(err) => eprintln!("Poem {poem_id}: {err}"),
        }
    }
    Ok(())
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
    fn ignores_non_verse_and_inactive_navigation() {
        let part = PoemPart::parse(r#"<z><v>Other</v></z><span class="je"></span>"#);
        assert!(part.text.is_empty());
        assert!(!part.next_exists);
    }
}
