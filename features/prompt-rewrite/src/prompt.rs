//! What the model is told when it rewrites a draft prompt: the three levels, the length each one
//! may reach, and the latest exchanges it reads to understand the draft.

/// How far a rewrite may develop the draft.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    Low,
    #[default]
    Medium,
    High,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Low, Level::Medium, Level::High];

    /// How many times the draft's length the rewrite may be.
    pub fn factor(self) -> usize {
        match self {
            Level::Low => 2,
            Level::Medium => 7,
            Level::High => 15,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Level::Low => "low",
            Level::Medium => "medium",
            Level::High => "high",
        }
    }

    pub fn parse(name: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|level| level.name() == name.trim())
    }

    fn guidance(self) -> &'static str {
        match self {
            Level::Low => "Clarify the request. Do not develop it.",
            Level::Medium => "Make the goal, the constraints given and the expected result explicit.",
            Level::High => "Write a complete, well structured request: context, goal, constraints and expected result. Never pad it to get longer.",
        }
    }
}

/// The length of a text as the limit counts it: its characters, surrounding blanks aside.
pub fn length(text: &str) -> usize {
    text.trim().chars().count()
}

/// The longest rewrite of `draft` that `level` accepts.
pub fn limit(draft: &str, level: Level) -> usize {
    length(draft).saturating_mul(level.factor())
}

/// Who wrote a message of the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    User,
    Agent,
}

/// How many exchanges (a message of the user and the answers to it) go with the draft.
pub const EXCHANGES: usize = 3;
const MESSAGE_CHARS: usize = 1500;
const TOTAL_CHARS: usize = 6000;

/// The latest exchanges of `messages` (oldest first) as the request quotes them. Each message is
/// cut at 1,500 characters; the oldest are left out past 6,000 in all.
pub fn history(messages: &[(Who, String)]) -> String {
    let start = messages
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, (who, _))| *who == Who::User)
        .nth(EXCHANGES - 1)
        .map_or(0, |(i, _)| i);
    let mut left = TOTAL_CHARS;
    let mut lines = Vec::new();
    for (who, text) in messages[start..].iter().rev() {
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let kept: String = text.chars().take(MESSAGE_CHARS.min(left)).collect();
        left -= kept.chars().count();
        let speaker = match who {
            Who::User => "User",
            Who::Agent => "Agent",
        };
        lines.push(format!("{speaker}: {kept}"));
        if left == 0 {
            break;
        }
    }
    lines.reverse();
    lines.join("\n\n")
}

/// The whole request for rewriting `draft`. `over` is the length of an answer that was refused for
/// being too long.
pub fn ask(draft: &str, level: Level, history: &str, over: Option<usize>) -> String {
    let limit = limit(draft, level);
    let mut out = format!(
        "You rewrite a draft prompt that the user is about to send to a coding agent, so the agent understands exactly what the user wants.

STRICT LIMIT: {limit} characters at most, spaces and line breaks included. A longer reply is rejected.

Level: {}

Rules:
- Keep the user's intent, scope and language. Do not translate.
- Keep file paths, code, commands, identifiers, URLs, @mentions and quoted text exactly as written.
- Never invent requirements, files, names or details the draft does not contain.
- The recent conversation, when given, only helps you understand the draft: add no request from it.
- Do not answer the prompt, and add no greetings, comments or explanations.
- Reply with the rewritten prompt only, as plain text, with no quotes or code fences around it.",
        level.guidance()
    );
    if let Some(got) = over {
        out.push_str(&format!("\n\nYour previous reply was {got} characters long, over the limit of {limit}. Make it shorter."));
    }
    if !history.is_empty() {
        out.push_str(&format!("\n\nRecent conversation:\n<conversation>\n{history}\n</conversation>"));
    }
    out.push_str(&format!("\n\nDraft prompt:\n<draft>\n{}\n</draft>", draft.trim()));
    out
}

#[cfg(test)]
#[path = "prompt_tests.rs"]
mod tests;
