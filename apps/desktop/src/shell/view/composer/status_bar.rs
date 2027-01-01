//! Cengokill's fork (issue #11): the status bar under the composer, off unless turned on. When it
//! is on, the box holds only its text and its add, mic and send buttons, and this row sits under
//! it: the project, where the session runs (Local or a worktree), its git branch, and on the right
//! the agent, model and effort pickers and a small context gauge. A click on the gauge opens the
//! context detail over the conversation.

use opencode_i18n::t;
use rune::{El, Side, Tx, el, icon, row, text};

use super::super::*;
use crate::popup::{self, Item, Menu, MenuButton as _};

use super::super::header::plugins::{Summary, context_bar, summary, toggle_context_popover};

const BAR_H: f32 = 28.0;
const BAR_TEXT: rune::TextStyle = rune::TextStyle::new(14.0, 440.0).lh(16.0).tracking(-0.04);
/// Points the bar rides up toward the box (`dock.rs` takes them off the dock's bottom padding).
pub(in crate::shell::view) const LIFT: f32 = 8.0;
const TIP_TEXT: rune::TextStyle = rune::TextStyle::new(12.0, 530.0).lh(16.0).features("\"tnum\"");
const GAUGE_KEY: &str = "status-context";

/// The bar for session `id`, or `None` while it is off. The composer dock gives up `LIFT` points
/// of its bottom padding while the bar is on (`dock.rs`) and the bar takes them back below, so the box
/// stays where it was and the bar sits that much closer to it.
pub(in crate::shell::view) fn bar(s: &App, p: &Pal, id: &str) -> Option<El> {
    if !crate::session::composer::status_bar::enabled(s) {
        return None;
    }
    let info = s.session_untracked(id)?;
    let dir = info.directory.to_string();
    let project = s.project_for_session(info);
    let name = project_or_dir(project, &dir);
    let server = crate::servers::runtime::active(s);
    let branch = s.sidebar_inbox.branches.get(server, &dir).map(str::to_owned);
    let project_id = project.map(|pr| pr.id.clone());
    let worktree = project.is_some_and(|pr| {
        let own = opencode_kit::path::trim(&pr.directory) == opencode_kit::path::trim(&dir);
        !own && s.project_worktrees(&pr.id, &pr.directory).iter().any(|w| opencode_kit::path::trim(w) == opencode_kit::path::trim(&dir))
    });
    let usage = summary(s, id);
    let selection = s.selection();
    let narrow = s.narrow();
    let inputs = (
        (p.theme, p.generation, p.dark),
        opencode_i18n::locale().id(),
        id,
        (name.as_str(), dir.as_str(), branch.as_deref(), worktree, narrow),
        (&selection.model, selection.agent.as_str()),
        usage.map(|u| (u.total, u.limit, u.percent, u.cost.to_bits())),
        crate::session::composer::status_bar::enabled(s),
    );
    let badge = crate::icons::badge(s, p, project, &name);
    let (name, dir, branch) = (name.clone(), dir.clone(), branch.clone());
    Some(rune::region_with(format!("status-bar-{id}"), inputs, move || {
        view(s, p, badge, name, dir, project_id, branch, worktree, usage, narrow)
    }))
}

/// The bar under the new-session page's composer, while it is on: the agent, model and effort
/// pickers the box gives up to it. Where the session starts is the page's own tray, and a draft has
/// no branch or context yet, so the rest of the bar waits for the session.
pub(in crate::shell::view) fn draft_bar(s: &App, p: &Pal) -> Option<El> {
    if !crate::session::composer::status_bar::enabled(s) {
        return None;
    }
    let line = row()
        .key("status-bar-line")
        .w_full()
        .min_h(36.0)
        .px(8.0)
        .gap(2.0)
        .center_y()
        .child(el().key("status-room").grow(1.0).min_w(0.0))
        .children(super::toolbar::pickers(s, p));
    Some(col().key("status-bar").w_full().child(line))
}

#[allow(clippy::too_many_arguments)]
fn view(s: &App, p: &Pal, badge: El, name: String, dir: String, project: Option<String>, branch: Option<String>, worktree: bool, usage: Option<Summary>, narrow: bool) -> El {
    let ghost = |key: &str, label: &str| {
        row().key(key.to_owned()).role("button").label(label.to_owned()).focus_default(p).hover_group_focus().h(BAR_H).pl(6.0).pr(8.0).gap(6.0).center_y().radius(opencode_ui::style::r(6.0)).shrink().min_w(0.0)
            .hover(p.hover)
            .press(p.pressed)
    };
    // The Claude Code app's look (Cengokill's fork): its words and glyphs in the text colour, a point larger.
    let words = |t: String| text(t).font(BAR_TEXT).color(opencode_ui::style::composer_ink(p)).truncate_fade();
    let chevron = || icon(&ic::CHEVRON_DOWN, 16.0).color(p.icon_muted);

    let (pdir, pproj) = (dir.clone(), project.clone());
    let project_btn = ghost("status-project", &name)
        .child(badge)
        .child(words(name.clone()))
        .child(chevron())
        .menu_button("status-project", move |s: &mut App, tx: &mut Tx| {
            let menu = Menu::new(t!("session.new.project.trigger.tooltip"))
                .min_width(200.0)
                .above()
                .item(Item::new("new", t!("command.session.new")).icon(&ic::PLUS))
                .item(Item::new("switch", t!("session.new.project.trigger.tooltip")))
                .separator()
                .item(Item::new("copy", t!("rune.statusBar.copyPath")).icon(&ic::OUTLINE_COPY));
            let dir = pdir.clone();
            popup::open_drawn(s, menu, "status-project".to_owned(), tx, move |s: &mut App, picked, tx| match picked {
                Some("new") => s.new_session_in(&dir, tx),
                Some("switch") => s.open_project_switcher(),
                Some("copy") => tx.copy(dir.clone()),
                _ => {}
            });
        });

    let place = if worktree { t!("rune.statusBar.worktree") } else { t!("rune.statusBar.local") };
    let (ldir, lproj) = (dir.clone(), pproj.clone());
    let place_btn = ghost("status-place", place)
        .child(icon(&ic::SERVER, 16.0).color(opencode_ui::style::composer_ink(p)))
        .child(words(place.to_owned()))
        .menu_button("status-place", move |s: &mut App, tx: &mut Tx| {
            let mut menu = Menu::new(place).min_width(200.0).above().item(Item::new("new", t!("command.session.new")).icon(&ic::PLUS));
            if lproj.is_some() {
                menu = menu.item(Item::new("worktree", t!("session.location.worktree")).icon(&ic::BRANCH));
            }
            let (dir, project) = (ldir.clone(), lproj.clone());
            popup::open_drawn(s, menu, "status-place".to_owned(), tx, move |s: &mut App, picked, tx| match (picked, project.as_deref()) {
                (Some("new"), _) => s.new_session_in(&dir, tx),
                (Some("worktree"), Some(id)) => s.open_project_worktrees(id, tx),
                _ => {}
            });
        });

    let mut line = row().key("status-bar-line").w_full().min_h(36.0).px(8.0).gap(2.0).center_y().child(project_btn).child(place_btn);
    if let Some(branch) = branch {
        let (copied, bproj) = (branch.clone(), pproj);
        let branch_btn = ghost("status-branch", &branch)
            .max_w(220.0)
            .child(icon(&ic::BRANCH, 16.0).color(opencode_ui::style::composer_ink(p)))
            .child(words(branch).dir(rune::Direction::Auto))
            .menu_button("status-branch", move |s: &mut App, tx: &mut Tx| {
                let mut menu = Menu::new(t!("rune.statusBar.changeBranch")).min_width(200.0).above();
                if bproj.is_some() {
                    menu = menu.item(Item::new("change", t!("rune.statusBar.changeBranch")));
                }
                menu = menu.item(Item::new("copy", t!("rune.statusBar.copyBranch")).icon(&ic::OUTLINE_COPY));
                let (name, project) = (copied.clone(), bproj.clone());
                popup::open_drawn(s, menu, "status-branch".to_owned(), tx, move |s: &mut App, picked, tx| match (picked, project.as_deref()) {
                    (Some("change"), Some(id)) => s.open_project_worktrees(id, tx),
                    (Some("copy"), _) => tx.copy(name.clone()),
                    _ => {}
                });
            });
        line = line.child(branch_btn);
    }
    line = line.child(el().key("status-room").grow(1.0).min_w(0.0));
    if !narrow {
        line = line.children(super::toolbar::pickers(s, p));
    }
    if let Some(u) = usage {
        let hint = if u.percent.is_some_and(|pc| pc >= 80) { t!("rune.statusBar.tipHigh") } else { t!("rune.statusBar.tip") };
        let figures = usage_words(&u);
        let gauge = row()
            .key(GAUGE_KEY)
            .role("button")
            .label(format!("{figures}. {hint}"))
            .hover_group()
            .size(26.0 + 12.0, BAR_H)
            .center()
            .radius(opencode_ui::style::r(6.0))
            .hover(p.hover)
            .press(p.pressed)
            .on_press(|s: &mut App, tx: &mut Tx| toggle_context_popover(s, GAUGE_KEY, Side::Top, tx))
            .child(context_bar(p, u.percent.unwrap_or(0)))
            .child(usage_tip(figures));
        line = line.child(gauge);
    }
    col().key("status-bar").w_full().center().px(DOCK_SIDE).pb(LIFT).child(line.max_w(session_view::style::dock_w() - 2.0 * DOCK_SIDE))
}

/// `n` tokens as the gauge's tooltip writes them: `190,2 k`, `400 k`, `1 M`.
fn tokens(n: u64) -> String {
    // From 999 950 on, one decimal of thousands would round to 1000.
    if n >= 999_950 {
        t!("rune.statusBar.millions", n = opencode_i18n::decimal(n as f64 / 1e6, 1))
    } else if n >= 1_000 {
        t!("rune.statusBar.thousands", n = opencode_i18n::decimal(n as f64 / 1e3, 1))
    } else {
        n.to_string()
    }
}

/// The context used, its window and the share of it; the count alone when the window isn't known.
fn usage_words(u: &Summary) -> String {
    match (u.limit, u.percent) {
        (Some(limit), Some(percent)) => {
            t!("rune.statusBar.usage", used = tokens(u.total), limit = tokens(limit), percent = percent)
        }
        _ => t!("rune.statusBar.usageUnknown", used = tokens(u.total)),
    }
}

/// The gauge's figures centred over it while it is hovered or focused, white on black in either
/// theme, as the Claude Code app's (Cengokill's fork, a deliberate difference from the app's own tooltips).
/// Where the pane ends too soon for that, it moves left just enough to stay whole.
fn usage_tip(words: String) -> El {
    // Room on both sides of the gauge for the widest figures, so the box centres on it.
    const ROOM: f32 = 120.0;
    let tip = row()
        .key("context-tip")
        .px(8.0)
        .py(4.0)
        .radius(6.0)
        .fill(rune::Color::BLACK)
        .a11y_hidden()
        .group_opacity(0.0, 1.0)
        .child(text(words).font(TIP_TEXT).color(rune::Color::WHITE).nowrap());
    let shift = tip_shift();
    row()
        .key("context-tip-room")
        .pin(Some(-ROOM - shift), None, Some(shift - ROOM), Some(BAR_H + 4.0))
        .justify_center()
        .child(tip)
}

/// How far left of centre the tooltip sits so it ends 8 points inside the session's pane.
fn tip_shift() -> f32 {
    let right = rune::memo::layout_with("session", |r| (r[0] + r[2]).round() as i32);
    let middle = rune::memo::layout_with(GAUGE_KEY, |r| (r[0] + r[2] / 2.0).round() as i32);
    let width = rune::memo::layout_with("context-tip", |r| r[2].ceil() as i32);
    let (Some(right), Some(middle), Some(width)) = (right, middle, width) else { return 0.0 };
    (middle + (width + 1) / 2 + 8 - right).max(0) as f32
}
