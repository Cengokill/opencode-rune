//! The app's side of the agent menu (`opencode_pickers::agent_menu`): the subagents and skills it
//! offers, and how often each agent and skill was used, kept in a file of the app's own.

use std::cell::RefCell;
use std::collections::HashMap;

use opencode_feature_mentions::{MentionsHost as _, Skill};
use opencode_i18n::t;
use opencode_kit::model::capitalize;
use opencode_kit::prompt::Prompt;
use opencode_pickers::PickerHost as _;
use opencode_pickers::agent_menu::{self, AgentMenu, COMMAND, Extra, SKILL, SUBAGENT};
use rune::Tx;

use crate::App;

const FILE: &str = "opencode.agent-usage.dat";
const KEY: &str = "log";

thread_local! {
    /// Counted again each time the menu opens; the menu only reads it while drawing.
    static COUNTS: RefCell<HashMap<String, u32>> = RefCell::default();
}

fn log() -> Vec<String> {
    // A log this version cannot read starts over rather than failing the menu.
    crate::storage::json(FILE, KEY).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

/// Counts the log again, as the menu opens.
pub(super) fn read(s: &App) {
    let counts = if s.persists() && crate::storage::is_ready() { agent_menu::counts(&log()) } else { HashMap::new() };
    COUNTS.set(counts);
}

/// The skills of the composer's folder.
fn skills(s: &App) -> &[Skill] {
    let server = crate::servers::runtime::active(s);
    let mentions = s.mentions();
    if s.live() {
        mentions.skills_for_matching(server, &s.composer_directory(), crate::servers::runtime::same_peer_key)
    } else {
        mentions.fixture_skills(server)
    }
}

/// The subagents and skills of the composer's folder, with the counts.
pub(super) fn menu(s: &App) -> AgentMenu {
    let server = crate::servers::runtime::active(s);
    let directory = s.composer_directory();
    let mentions = s.mentions();
    let agents = if s.live() {
        mentions.agents_for_matching(server, &directory, crate::servers::runtime::same_peer_key)
    } else {
        mentions.agents_for(server, &directory)
    };
    let extras = agents
        .iter()
        .map(|(name, _)| Extra { key: format!("{SUBAGENT}{name}"), label: capitalize(name), note: t!("rune.agentMenu.subagent").to_owned() })
        .chain(skills(s).iter().map(|sk| Extra { key: format!("{SKILL}{}", sk.id), label: sk.name.clone(), note: t!("rune.agentMenu.skill").to_owned() }))
        .collect();
    let mut used = COUNTS.with_borrow(Clone::clone);
    agent_menu::credit_commands(&mut used, skills(s).iter().map(|sk| (sk.id.as_str(), sk.name.as_str())));
    AgentMenu { extras, used }
}

/// The person picked a subagent or a skill: it is mentioned where the caret is.
pub(super) fn mention(s: &mut App, key: &str, tx: &mut Tx) {
    // A skill is inserted under its id, as from the `@` list.
    let name = match key.strip_prefix(SKILL) {
        Some(id) => skills(s).iter().find(|sk| sk.id == id).map(|sk| sk.id.clone()),
        None => key.strip_prefix(SUBAGENT).map(str::to_owned),
    };
    let Some(name) = name else { return };
    opencode_feature_mentions::insert_pill_mention(&mut s.composer, key.to_owned(), &name, None);
    s.suggest_edited();
    s.composer.focused = true;
    tx.instant();
    if key.starts_with(SKILL) {
        crate::achievements::report::did(s, "boite");
    }
}

/// `prompt` goes out: counts its agent, the agents it mentions and the skills it names.
pub(crate) fn record(s: &App, prompt: &Prompt) {
    if !s.persists() || !crate::storage::is_ready() {
        return;
    }
    let agent = prompt.agent.clone().unwrap_or_else(|| s.selection().agent);
    // A skill can also run as a `/` command of its own name. The folder's skills may not be loaded
    // yet: the command's name is logged then, and matched when the menu counts.
    let command = prompt.command.as_deref().map(|c| match skills(s).iter().find(|sk| sk.name == c || sk.id == c) {
        Some(sk) => format!("{SKILL}{}", sk.id),
        None => format!("{COMMAND}{c}"),
    });
    let keys = Some(agent)
        .filter(|a| !a.is_empty())
        .into_iter()
        .chain(prompt.agents.iter().map(|a| format!("{SUBAGENT}{}", a.name)))
        .chain(prompt.skills.iter().map(|sk| format!("{SKILL}{}", sk.id)))
        .chain(command);
    if let Ok(json) = serde_json::to_string(&agent_menu::log_add(log(), keys)) {
        crate::storage::set(FILE, KEY, json);
    }
}
