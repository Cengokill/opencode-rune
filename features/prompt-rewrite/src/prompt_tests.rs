use super::*;

#[test]
fn each_level_limits_the_length_from_the_trimmed_draft() {
    let draft = "  répare le bug  ";
    assert_eq!(length(draft), 13);
    assert_eq!(limit(draft, Level::Low), 26);
    assert_eq!(limit(draft, Level::Medium), 91);
    assert_eq!(limit(draft, Level::High), 195);
}

#[test]
fn the_request_states_the_limit_and_the_refused_length() {
    let first = ask("répare le bug", Level::Low, "", None);
    assert!(first.contains("26 characters at most"));
    assert!(!first.contains("previous reply"));
    assert!(!first.contains("<conversation>"));
    let again = ask("répare le bug", Level::Low, "User: salut", Some(40));
    assert!(again.contains("previous reply was 40 characters long, over the limit of 26"));
    assert!(again.contains("<conversation>\nUser: salut\n</conversation>"));
}

#[test]
fn only_the_last_three_exchanges_are_quoted() {
    let messages: Vec<(Who, String)> = (1..=4)
        .flat_map(|i| [(Who::User, format!("question {i}")), (Who::Agent, format!("réponse {i}"))])
        .collect();
    let out = history(&messages);
    assert!(!out.contains("question 1") && !out.contains("réponse 1"));
    assert!(out.starts_with("User: question 2"));
    assert!(out.ends_with("Agent: réponse 4"));
}

#[test]
fn long_messages_are_cut_and_the_oldest_dropped() {
    let messages: Vec<(Who, String)> = (0..6).map(|i| (if i % 2 == 0 { Who::User } else { Who::Agent }, "é".repeat(2000))).collect();
    let out = history(&messages);
    assert_eq!(out.chars().filter(|c| *c == 'é').count(), 6000);
}

#[test]
fn a_level_reads_back_from_its_name() {
    for level in Level::ALL {
        assert_eq!(Level::parse(level.name()), Some(level));
    }
    assert_eq!(Level::parse("max"), None);
}
