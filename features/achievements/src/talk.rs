//! What is kept of each recent session, for the achievements one session must earn.

use serde::{Deserialize, Serialize};

/// Sessions remembered; the one touched longest ago goes first.
const KEPT: usize = 60;
/// Files and tools remembered of one, past the most any achievement asks for.
const FILES: usize = 60;
const TOOLS: usize = 12;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Talk {
    id: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub compactions: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub forks: u64,
    /// How many forks lead to it.
    #[serde(skip_serializing_if = "is_zero")]
    pub depth: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub added: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub removed: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub replies: u64,
    /// Tokens the model read, from cache or not.
    #[serde(skip_serializing_if = "is_zero")]
    pub read: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub cached: u64,
    /// Test runs failed in a row.
    #[serde(skip_serializing_if = "is_zero")]
    pub failures: u64,
    /// Whether its agent has a plan with steps left.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub planned: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<u32>,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Talk {
    /// Adds an edited file; how many there are.
    pub fn file(&mut self, path: &str) -> u64 {
        insert(&mut self.files, hash(path), FILES)
    }

    /// Adds a used tool; how many there are.
    pub fn tool(&mut self, name: &str) -> u64 {
        insert(&mut self.tools, hash(name), TOOLS)
    }
}

/// The recent sessions, the latest last.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Talks(Vec<Talk>);

impl Talks {
    /// The session's entry, made when there is none, and now the latest.
    pub fn of(&mut self, session: &str) -> &mut Talk {
        let id = hash(session);
        let talk = match self.0.iter().position(|t| t.id == id) {
            Some(at) => self.0.remove(at),
            None => {
                if self.0.len() >= KEPT {
                    self.0.remove(0);
                }
                Talk { id, ..Talk::default() }
            }
        };
        self.0.push(talk);
        let last = self.0.len() - 1;
        &mut self.0[last]
    }
}

/// Adds `value` to `set` unless it is there or the set is full; its size.
pub fn insert(set: &mut Vec<u32>, value: u32, most: usize) -> u64 {
    if set.len() < most && !set.contains(&value) {
        set.push(value);
    }
    set.len() as u64
}

/// FNV-1a: the same in every version of the app, since hashes are saved.
pub fn hash(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
