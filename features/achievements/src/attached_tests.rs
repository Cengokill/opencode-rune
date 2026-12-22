use opencode_kit::prompt::{FileInput, Mention, PathAttachment, Prompt};

use super::{Attached, attached};

fn mention(text: &str) -> Mention {
    Mention { start: 0, end: text.len(), text: text.into() }
}

fn image(mentioned: Option<&str>) -> FileInput {
    FileInput { mention: mentioned.map(mention), ..FileInput::inline("image.png", "image/png", [1, 2, 3].into()) }
}

fn file_mention() -> FileInput {
    FileInput {
        uri: "file:///repo/src/main.rs".into(),
        name: "main.rs".into(),
        mime: Some("text/plain".into()),
        mention: Some(mention("@src/main.rs")),
        inline: None,
    }
}

#[test]
fn a_pasted_image_is_an_image_not_a_mention() {
    let prompt = Prompt { files: vec![image(Some("@image.png"))], ..Prompt::default() };
    assert_eq!(attached(&prompt), Attached { images: 1, files: 0, mentions: 0 });
}

#[test]
fn an_image_mentioned_twice_counts_once() {
    let prompt = Prompt { files: vec![image(Some("@image.png")), image(Some("@image.png"))], ..Prompt::default() };
    assert_eq!(attached(&prompt), Attached { images: 1, files: 0, mentions: 0 });
}

#[test]
fn a_file_mention_is_a_mention_only() {
    let prompt = Prompt { files: vec![file_mention()], ..Prompt::default() };
    assert_eq!(attached(&prompt), Attached { images: 0, files: 0, mentions: 1 });
}

#[test]
fn an_image_uploaded_by_path_or_kept_by_the_server_is_an_image() {
    let prompt = Prompt {
        files: vec![FileInput { uri: "media:abc".into(), name: "a.png".into(), mime: Some("image/png".into()), ..FileInput::default() }],
        attachments: vec![PathAttachment {
            name: "b.png".into(),
            mime: "image/png".into(),
            path: "/tmp/b.png".into(),
            mentions: vec![mention("@b.png")],
        }],
        ..Prompt::default()
    };
    assert_eq!(attached(&prompt), Attached { images: 2, files: 0, mentions: 0 });
}

#[test]
fn mixed_attachments_and_mentions_are_told_apart() {
    let prompt = Prompt {
        text: "see @session:ses_1".into(),
        display_text: Some("see @Other".into()),
        files: vec![image(None), FileInput::inline("notes.txt", "text/plain", [4].into()), file_mention()],
        ..Prompt::default()
    };
    assert_eq!(attached(&prompt), Attached { images: 1, files: 1, mentions: 2 });
}
