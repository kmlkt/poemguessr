use super::*;

fn poem(sizes: &[usize]) -> Poem {
    let mut p = Poem {
        urls: vec!["https://example.org/a".into()],
        ..Default::default()
    };
    for &size in sizes {
        let start = p.lines.len();
        p.lines.extend((0..size).map(|i| format!("line {i}")));
        p.stanzas.push(Stanza {
            lines: start..p.lines.len(),
            page: 0,
        });
    }
    p
}

#[test]
fn handles_short_long_and_adjacent_stanzas() {
    let mut rng = rand::rng();
    assert_eq!(excerpt(&poem(&[2]), &mut rng), 0..2);
    for _ in 0..50 {
        assert_eq!(excerpt(&poem(&[2, 2]), &mut rng), 0..4);
        let r = excerpt(&poem(&[30]), &mut rng);
        assert_eq!(r.len(), 12);
        assert!(r.end <= 30);
    }
}

fn config() -> Config {
    toml::from_str("[authors]\nA=[3,1]\nB=[0,4294967295]\nC=[2,1]\nD=[1,1]\nE=[4,0]").unwrap()
}

fn database() -> PoemDatabase {
    let authors = ["A", "B", "C", "D", "E", "F"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| Author {
            name: name.into(),
            poems: vec![Poem {
                id: 983 + i as u16,
                ..poem(&[20])
            }],
        })
        .collect();
    PoemDatabase { authors }
}

#[test]
fn question_wire_format() {
    let question = Question {
        source: Source::ILibrary,
        poem_id: 983,
        authors: [0, 1, 2, 3],
        start: 12,
        len: 4,
    };
    assert_eq!(question.encode(), "aQPXAAECAwAMBA");
    assert_eq!(Question::decode(&question.encode()), Some(question));
}

#[test]
fn links_survive_reweighting_and_database_changes() {
    let game = Game::new(database(), config()).unwrap();
    let question = game.generate().unwrap();
    assert_eq!(question.authors, [0, 1, 2, 3]);
    let code = question.encode();
    let before = game.resolve(&code).unwrap();
    assert_eq!(before.choices, ["A", "B", "C", "D"]);

    let mut db = database();
    for (i, author) in db.authors.iter_mut().enumerate() {
        author.poems.insert(
            0,
            Poem {
                id: i as u16,
                ..poem(&[4])
            },
        );
    }
    db.authors.push(Author {
        name: "G".into(),
        poems: vec![Poem {
            id: 42,
            ..poem(&[8])
        }],
    });
    db.authors.reverse();
    let mut config = config();
    config.authors.get_mut(before.answer).unwrap().weight = 0;
    config.authors.insert(
        "G".into(),
        AuthorConfig {
            id: 255,
            weight: 10,
        },
    );
    let updated = Game::new(db, config).unwrap();
    let after = updated.resolve(&code).unwrap();
    assert_eq!(after.answer, before.answer);
    assert_eq!(after.choices, before.choices);
    assert_eq!(after.poem.id, before.poem.id);
    assert_eq!(after.excerpt, before.excerpt);
    assert!(updated.generate().unwrap().authors.contains(&255));
}

#[test]
fn rejects_invalid_questions() {
    let game = Game::new(database(), config()).unwrap();
    let code = "aQPXAAECAwAMBA";
    assert_eq!(game.resolve(code).unwrap().answer, "A");
    for invalid in [
        "123",
        "!!!!!!!!!!!!!!",
        "AAAAAAAAAAAAAA",
        "aQPXAAECAwAMBA==",
    ] {
        assert!(game.resolve(invalid).is_none());
    }
    let valid = Question::decode(code).unwrap();
    for invalid in [
        Question {
            poem_id: 0,
            ..valid
        },
        Question {
            authors: [0, 1, 2, 4],
            ..valid
        },
        Question {
            authors: [0, 1, 3, 5],
            ..valid
        },
        Question {
            authors: [0, 1, 3, 3],
            ..valid
        },
        Question {
            authors: [1, 0, 2, 3],
            ..valid
        },
        Question { start: 17, ..valid },
        Question { len: 0, ..valid },
        Question {
            start: 0,
            len: 13,
            ..valid
        },
    ] {
        assert!(game.resolve(&invalid.encode()).is_none());
    }
}

#[test]
fn rejects_duplicate_ids() {
    let mut duplicate = config();
    duplicate.authors.get_mut("E").unwrap().id = 0;
    assert!(Game::new(database(), duplicate).is_err());
    let mut db = database();
    db.authors[1].poems[0].id = db.authors[0].poems[0].id;
    assert!(Game::new(db, config()).is_err());
}

#[test]
fn source_is_on_first_displayed_page_only_after_answer() {
    let mut p = poem(&[4, 4]);
    p.urls.push("https://example.org/b".into());
    p.stanzas[1].page = 1;
    let render = |answer| {
        crate::ui::page(
            Problem {
                answer: "A",
                choices: ["A", "B", "C", "D"],
                poem: &p,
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
