//! What the host reports.

use rune::LocalTime;

/// When a signal happened.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub ms: i64,
    pub local: LocalTime,
}

impl Now {
    pub fn at(ms: i64) -> Self {
        Self { ms, local: LocalTime::at(ms) }
    }

    /// Days since 1970-01-01 on the user's calendar.
    pub(crate) fn day(&self) -> i64 {
        (self.ms.div_euclid(1000) + i64::from(self.local.offset)).div_euclid(86_400)
    }

    pub(crate) fn is_friday(&self) -> bool {
        // 1970-01-01 was a Thursday.
        self.day().rem_euclid(7) == 1
    }
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Done,
    Failed,
    /// The user stopped it.
    Stopped,
}

/// The steps an agent writes itself and ticks off, after it last wrote them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Some are left: the chat shows them.
    Open,
    /// Every one is completed.
    Done,
    /// There is none left, and not every one was completed.
    Dropped,
}

/// A file a tool changed.
#[derive(Clone, Copy, Debug)]
pub struct Edit<'a> {
    pub path: &'a str,
    /// The file did not exist before.
    pub created: bool,
    pub added: u64,
    pub removed: u64,
}

/// A message as the composer sent it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sent<'a> {
    pub session: &'a str,
    pub text: &'a str,
    pub images: usize,
    /// Attached files that are not images.
    pub files: usize,
    pub mentions: usize,
    /// Whether it goes to the agent that plans without changing anything.
    pub plans: bool,
    /// Whether it quotes the conversation.
    pub quotes: bool,
    /// Whether it carries a comment on lines of a file.
    pub line_comment: bool,
    /// The project's main folder; empty when unknown.
    pub project: &'a str,
    /// The folder the session works in, when it is a worktree of the project.
    pub worktree: Option<&'a str>,
}

#[derive(Clone, Copy, Debug)]
pub enum Signal<'a> {
    /// The app was opened, or is still open an hour later.
    Here,
    /// The achievement `0`'s own condition was met.
    Did(&'static str),
    Sent(Sent<'a>),
    /// A session that is nobody's subagent was created.
    Created,
    Forked { session: &'a str, from: &'a str },
    /// A run started. `root` is false for a subagent's.
    Started { session: &'a str, root: bool },
    /// A run ended; the user had watched it untouched for `watched_ms`.
    Ended { session: &'a str, end: End, watched_ms: i64 },
    /// A step ended: the model that replied and its tokens.
    Step { session: &'a str, model: &'a str, input: u64, output: u64, cached: u64, cache_written: u64 },
    Compacted { session: &'a str, by_hand: bool },
    Undone { session: &'a str },
    Redone { session: &'a str },
    Tool { session: &'a str, name: &'a str },
    Edited { session: &'a str, edits: &'a [Edit<'a>] },
    /// A test command finished.
    Tests { session: &'a str, passed: bool },
    Skill { name: &'a str },
    Plan { session: &'a str, plan: Plan },
    /// A run's session came back on screen.
    Visited { session: &'a str },
    /// The user touched the app again after `away_ms`.
    Back { away_ms: i64 },
    Shortcut(&'a str),
    /// Theme `id` shows, of `provided` built-in ones.
    Theme { id: &'a str, provided: u64 },
    SideQuestion,
    Subagents(u64),
    McpServers(u64),
    Queued(u64),
    Running(u64),
    Tabs(u64),
    BrickScore(u64),
    Combo(u64),
}
