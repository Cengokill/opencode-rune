//! The shape of an achievement, its branch and its grade, and the ranks points lead to.

use std::sync::OnceLock;

use opencode_i18n::{Key, key};
use rune::Icon;
use rustc_hash::FxHashMap;

use crate::icons;
use crate::meter::Meter;
use crate::table::ALL;

/// How much an achievement asks for; each grade has its own frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grade {
    Task,
    Objective,
    Challenge,
    /// Tied to a date, so worth nothing and left out of every total to complete.
    Feat,
}

impl Grade {
    pub fn points(self) -> u32 {
        match self {
            Self::Task => 5,
            Self::Objective => 10,
            Self::Challenge => 25,
            Self::Feat => 0,
        }
    }

    pub fn frame(self) -> &'static Icon {
        match self {
            Self::Task => &icons::FRAME_TASK,
            Self::Objective => &icons::FRAME_OBJECTIVE,
            Self::Challenge => &icons::FRAME_CHALLENGE,
            Self::Feat => &icons::FRAME_FEAT,
        }
    }

    pub fn name(self) -> Key {
        match self {
            Self::Task => key!("rune.achievements.grade.task"),
            Self::Objective => key!("rune.achievements.grade.objective"),
            Self::Challenge => key!("rune.achievements.grade.challenge"),
            Self::Feat => key!("rune.achievements.grade.feat"),
        }
    }

    /// What its toast says over its name.
    pub fn earned(self) -> Key {
        match self {
            Self::Task => key!("rune.achievements.earned.task"),
            Self::Objective => key!("rune.achievements.earned.objective"),
            Self::Challenge => key!("rune.achievements.earned.challenge"),
            Self::Feat => key!("rune.achievements.earned.feat"),
        }
    }
}

/// A tree of achievements, with its colour on light and dark pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Branch {
    #[default]
    Start,
    Context,
    Agents,
    Code,
    Workshop,
    Endurance,
    Meanwhile,
    Secrets,
}

impl Branch {
    pub const ALL: [Branch; 8] = [
        Self::Start,
        Self::Context,
        Self::Agents,
        Self::Code,
        Self::Workshop,
        Self::Endurance,
        Self::Meanwhile,
        Self::Secrets,
    ];

    /// Its name in files, such as its variant of a sound.
    pub fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Context => "context",
            Self::Agents => "agents",
            Self::Code => "code",
            Self::Workshop => "workshop",
            Self::Endurance => "endurance",
            Self::Meanwhile => "meanwhile",
            Self::Secrets => "secrets",
        }
    }

    pub fn name(self) -> Key {
        match self {
            Self::Start => key!("rune.achievements.branch.debut"),
            Self::Context => key!("rune.achievements.branch.contexte"),
            Self::Agents => key!("rune.achievements.branch.agents"),
            Self::Code => key!("rune.achievements.branch.code"),
            Self::Workshop => key!("rune.achievements.branch.atelier"),
            Self::Endurance => key!("rune.achievements.branch.endurance"),
            Self::Meanwhile => key!("rune.achievements.branch.pause"),
            Self::Secrets => key!("rune.achievements.branch.secrets"),
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Self::Start => &icons::SPROUT,
            Self::Context => &icons::LAYERS,
            Self::Agents => &icons::BOT,
            Self::Code => &icons::CODE,
            Self::Workshop => &icons::PALETTE,
            Self::Endurance => &icons::MOUNTAIN,
            Self::Meanwhile => &icons::GAMEPAD_2,
            Self::Secrets => &icons::KEY,
        }
    }

    /// `0xRRGGBB` on a light page, then on a dark one.
    pub fn color(self) -> (u32, u32) {
        match self {
            Self::Start => (0x19_8b43, 0x6b_d586),
            Self::Context => (0x00_7d9b, 0x65_d9eb),
            Self::Agents => (0x71_52f4, 0x9e_99f7),
            Self::Code => (0xb3_5624, 0xff_a478),
            Self::Workshop => (0xc8_3d8b, 0xf7_99c6),
            Self::Endurance => (0x8e_7231, 0xf2_cf76),
            Self::Meanwhile => (0x3b_5cf6, 0x76_98fd),
            Self::Secrets => (0xb8_2d35, 0xf1_7471),
        }
    }
}

/// What earns an achievement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Done once: the host or the record names it.
    Once,
    /// A meter at this value.
    Reach(Meter, u64),
    /// Other achievements.
    Rule(Rule),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Every visible achievement of one branch.
    Branch,
    /// Every visible achievement.
    Visible,
    /// Every achievement, secrets included.
    Everything,
}

#[derive(Debug)]
pub struct Achievement {
    pub id: &'static str,
    /// The id of the one to earn first; empty for a root.
    pub parent: &'static str,
    pub branch: Branch,
    pub grade: Grade,
    pub secret: bool,
    /// Asks for something a server can have off: shown and worth its points, but left out of
    /// what completes a branch or the page.
    pub extra: bool,
    pub icon: &'static Icon,
    pub goal: Goal,
    pub name: Key,
    pub how: Key,
}

pub fn all() -> &'static [Achievement] {
    ALL
}

struct Links {
    index: FxHashMap<&'static str, usize>,
    parent: Vec<Option<usize>>,
}

fn links() -> &'static Links {
    static LINKS: OnceLock<Links> = OnceLock::new();
    LINKS.get_or_init(|| {
        let index: FxHashMap<_, _> = ALL.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
        let parent = ALL.iter().map(|a| index.get(a.parent).copied()).collect();
        Links { index, parent }
    })
}

/// Where achievement `id` is in [`all`].
pub fn find(id: &str) -> Option<usize> {
    links().index.get(id).copied()
}

/// Where the parent of achievement `at` is in [`all`]; `None` for a root.
pub fn parent(at: usize) -> Option<usize> {
    links().parent.get(at).copied().flatten()
}

/// A title points lead to.
#[derive(Debug)]
pub struct Rank {
    pub from: u32,
    pub name: Key,
}

pub static RANKS: [Rank; 7] = [
    Rank { from: 0, name: key!("rune.achievements.rank.trainee") },
    Rank { from: 50, name: key!("rune.achievements.rank.apprentice") },
    Rank { from: 150, name: key!("rune.achievements.rank.journeyman") },
    Rank { from: 350, name: key!("rune.achievements.rank.artisan") },
    Rank { from: 650, name: key!("rune.achievements.rank.master") },
    Rank { from: 1000, name: key!("rune.achievements.rank.architect") },
    Rank { from: 1340, name: key!("rune.achievements.rank.legend") },
];

/// The rank `points` gives and the next one, if any.
pub fn rank(points: u32) -> (&'static Rank, Option<&'static Rank>) {
    let at = RANKS.iter().rposition(|r| points >= r.from).unwrap_or(0);
    (&RANKS[at], RANKS.get(at + 1))
}

pub fn total_points() -> u32 {
    ALL.iter().map(|a| a.grade.points()).sum()
}
