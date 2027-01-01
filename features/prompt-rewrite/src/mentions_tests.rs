use super::*;

#[test]
fn a_mention_kept_in_the_text_stays_a_mention() {
    let original = Entry { text: "lis @a.rs puis @b.rs".to_owned(), pills: vec![(4..9, "a".to_owned()), (15..20, "b".to_owned())] };
    let out = keep(&original, "Lis d'abord @b.rs, puis le reste.".to_owned());
    assert_eq!(out.pills, vec![(12..17, "b".to_owned())]);
}

#[test]
fn the_same_mention_twice_takes_two_places() {
    let original = Entry { text: "@a @a".to_owned(), pills: vec![(0..2, "1".to_owned()), (3..5, "2".to_owned())] };
    let out = keep(&original, "Voir @a et @a.".to_owned());
    assert_eq!(out.pills, vec![(5..7, "1".to_owned()), (11..13, "2".to_owned())]);
}

#[test]
fn a_mention_does_not_attach_to_the_start_of_a_longer_name() {
    let original = Entry { text: "@a et @a.rs".to_owned(), pills: vec![(0..2, "1".to_owned()), (6..11, "2".to_owned())] };
    let out = keep(&original, "Compare @a.rs avec @a.".to_owned());
    assert_eq!(out.pills, vec![(8..13, "2".to_owned()), (19..21, "1".to_owned())]);
}

#[test]
fn a_project_or_model_mention_with_spaces_and_dots_stays_whole() {
    let text = "compare @Claude Opus 5 et @mon projet".to_owned();
    let original = Entry { text, pills: vec![(8..22, "model".to_owned()), (26..37, "project".to_owned())] };
    let out = keep(&original, "Dans @mon projet, compare avec @Claude Opus 5.5, pas @Claude Opus 5.".to_owned());
    assert_eq!(out.pills, vec![(5..16, "project".to_owned()), (53..67, "model".to_owned())]);
}
