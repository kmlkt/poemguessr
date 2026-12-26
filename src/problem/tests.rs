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
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    assert_eq!(excerpt(&poem(&[2]), &mut rng), 0..2);
    for _ in 0..50 {
        assert_eq!(excerpt(&poem(&[2, 2]), &mut rng), 0..4);
        let r = excerpt(&poem(&[30]), &mut rng);
        assert_eq!(r.len(), 12);
        assert!(r.end <= 30);
    }
}

#[test]
fn deterministic_distinct_weighted_choices() {
    let config = toml::from_str("default_weight=1\n[authors]\nA=0\nB=4294967295").unwrap();
    let authors = ["A", "B", "C", "D", "E"]
        .map(|name| Author {
            name: name.into(),
            poems: vec![poem(&[20])],
        })
        .into();
    let game = Game::new(PoemDatabase { authors }, config);
    let q = game.question(42);
    assert_eq!(q.answer, "B");
    assert_eq!(q.choices, ["B", "C", "D", "E"]);
    assert_eq!(q.excerpt, game.question(42).excerpt);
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
