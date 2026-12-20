//! What the achievements count.

/// One thing counted: a running total, the highest value seen, or how many different values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Meter {
    /// Different projects worked in.
    Projects,
    /// Different keyboard shortcuts used.
    Shortcuts,
    /// Different models that replied.
    Models,
    /// Most compactions of one session.
    Compactions,
    /// Most forks of one session.
    Forks,
    /// Longest chain of forks.
    ForkDepth,
    /// Side questions asked.
    Asides,
    /// Most subagents at work at once.
    Subagents,
    /// Most different tools used in one session.
    Tools,
    /// Different skills used that were created here.
    OwnSkills,
    /// Most MCP servers connected at once.
    McpServers,
    /// Most messages queued at once.
    Queued,
    /// Most lines removed beyond those added, in one reply.
    ReplyCut,
    /// The same, in one session.
    TalkCut,
    /// Different languages edited.
    Languages,
    /// Most worktrees of one project with a session.
    Worktrees,
    /// Most files edited in one session.
    TalkFiles,
    /// Different built-in themes tried.
    Themes,
    /// Most tabs open at once.
    Tabs,
    /// Sessions created.
    Talks,
    /// Days of use.
    Days,
    /// Tokens processed.
    Tokens,
    /// Lines added.
    LinesAdded,
    /// Longest reply, in minutes.
    ReplyMinutes,
    /// Best brick breaker score.
    BrickScore,
    /// Best brick breaker multiplier.
    Combo,
    /// Most sessions at work at once.
    Running,
    /// Messages thanking the agent.
    Thanks,
    /// Most returns to one session during one reply.
    Visits,
}

impl Meter {
    /// The name the record is saved under.
    pub fn key(self) -> &'static str {
        match self {
            Self::Projects => "projects",
            Self::Shortcuts => "shortcuts",
            Self::Models => "models",
            Self::Compactions => "compactions",
            Self::Forks => "forks",
            Self::ForkDepth => "forkDepth",
            Self::Asides => "asides",
            Self::Subagents => "subagents",
            Self::Tools => "tools",
            Self::OwnSkills => "ownSkills",
            Self::McpServers => "mcpServers",
            Self::Queued => "queued",
            Self::ReplyCut => "replyCut",
            Self::TalkCut => "talkCut",
            Self::Languages => "languages",
            Self::Worktrees => "worktrees",
            Self::TalkFiles => "talkFiles",
            Self::Themes => "themes",
            Self::Tabs => "tabs",
            Self::Talks => "talks",
            Self::Days => "days",
            Self::Tokens => "tokens",
            Self::LinesAdded => "linesAdded",
            Self::ReplyMinutes => "replyMinutes",
            Self::BrickScore => "brickScore",
            Self::Combo => "combo",
            Self::Running => "running",
            Self::Thanks => "thanks",
            Self::Visits => "visits",
        }
    }
}
