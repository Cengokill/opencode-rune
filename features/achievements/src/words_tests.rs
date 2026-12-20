//! What the achievements read into commands and text.

use super::*;

#[test]
fn test_commands_are_recognised() {
    for command in [
        "cargo test",
        "cargo nextest run",
        "npm test",
        "CI=1 npm run test:unit",
        "pnpm vitest run",
        "python -m pytest -q",
        "uv run pytest",
        "go test ./...",
        "dotnet test",
        "C:\\tools\\jest.cmd --watch",
        "cd app && bun test",
        "\"/usr/bin/pytest\" tests",
    ] {
        assert!(is_test_command(command), "{command} runs tests");
    }
}

#[test]
fn other_commands_are_not_tests() {
    for command in ["cargo build", "npm install", "git commit -m test", "echo test", "ls tests", "python main.py", ""] {
        assert!(!is_test_command(command), "{command} runs no tests");
    }
}

#[test]
fn exit_codes_decide_first() {
    assert_eq!(tests_passed(r#"{"exitCode":0}"#), Some(true));
    assert_eq!(tests_passed(r#"{"exitCode":0} {"exitCode": 1}"#), Some(false));
    assert_eq!(tests_passed(r#"{"exitCode":10}"#), Some(false));
}

#[test]
fn runner_summaries_are_read() {
    assert_eq!(tests_passed("test result: ok. 12 passed; 0 failed"), Some(true));
    assert_eq!(tests_passed("test result: FAILED. 11 passed; 1 failed"), Some(false));
    assert_eq!(tests_passed("Tests: 3 failed, 9 passed"), Some(false));
    assert_eq!(tests_passed("FAILED (errors=1)"), Some(false));
    assert_eq!(tests_passed("ok\n"), Some(true));
    assert_eq!(tests_passed("line one\\nTests: 4 passed"), Some(true));
    assert_eq!(tests_passed("what may fail later"), None);
    assert_eq!(tests_passed("nothing to say"), None);
}

#[test]
fn a_not_found_needs_the_number_and_an_error() {
    assert!(mentions_not_found("HTTP 404 Not Found"));
    assert!(mentions_not_found("Error: status 404"));
    assert!(!mentions_not_found("page 4040 loaded"));
    assert!(!mentions_not_found("there are 404 items"));
}

#[test]
fn thanks_in_several_languages() {
    for text in ["Merci beaucoup !", "thanks", "Thank you", "danke", "ありがとう", "спасибо"] {
        assert!(thanks(text), "{text} thanks the agent");
    }
    assert!(!thanks("thanksgiving menu"));
    assert!(!thanks("fix the merging"));
}

#[test]
fn languages_by_extension() {
    assert_eq!(language("src/main.rs"), Some("rust"));
    assert_eq!(language("C:\\app\\View.TSX"), Some("typescript"));
    assert_eq!(language("Dockerfile"), Some("dockerfile"));
    assert_eq!(language("notes.unknown"), None);
}

#[test]
fn a_skill_is_its_folder() {
    assert_eq!(skill_of(".claude/skills/review/SKILL.md"), Some("review"));
    assert_eq!(skill_of("skills\\deploy\\skill.md"), Some("deploy"));
    assert_eq!(skill_of("SKILL.md"), None);
    assert_eq!(skill_of("skills/review/README.md"), None);
}
