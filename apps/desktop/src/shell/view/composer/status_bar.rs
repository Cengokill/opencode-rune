//! Cengokill's fork (issue #11): a thin status bar under the composer, off unless turned on. It
//! shows the active agent and model, and the context the conversation has used (a small gauge and
//! `42k / 200k (21 %)`), with the session's cost when there is one. The usage reddens near the
//! limit, a click on it opens the Context tab, and a right-click offers to hide the bar.

use opencode_i18n::t;
use opencode_plugin_runtime::i18n::number as format_number;
use opencode_plugin_spec::{NumberFormat, NumberNotation, NumberStyle};
use rune::{El, PointerPress, PopupItem, PopupMenu, TextStyle, Tx, col, el, row, text};

use crate::App;
use crate::palette::Pal;
use crate::pickers::PickerHost as _;

use super::super::header::plugins::{Summary, summary, toggle_context_panel};

const BAR_H: f32 = 22.0;
const GAUGE_W: f32 = 48.0;
const GAUGE_H: f32 = 4.0;
/// Usage at which the figure turns to the warning colour, then to the danger colour.
const WARN: u32 = 80;
const CRIT: u32 = 95;
const META: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0).features("\"tnum\"");

/// The bar for session `id`, or `None` while it is off.
pub(in crate::shell::view) fn bar(s: &App, p: &Pal, id: &str) -> Option<El> {
    if !crate::session::composer::status_bar::enabled(s) || s.session_untracked(id).is_none() {
        return None;
    }
    let selection = s.selection();
    let agent = selection.agent.clone();
    let model = session_view::TimelineHost::model_name(s, &selection.model);
    let usage = summary(s, id);
    let narrow = s.narrow();
    let inputs = (
        (p.theme, p.generation, p.dark),
        opencode_i18n::locale().id(),
        agent.as_str(),
        model.as_str(),
        usage.map(|u| (u.total, u.limit, u.percent, u.cost.to_bits(), u.show_cost)),
        narrow,
    );
    Some(rune::region_with(format!("status-bar-{id}"), inputs, || view(p, &agent, &model, usage, narrow)))
}

fn view(p: &Pal, agent: &str, model: &str, usage: Option<Summary>, narrow: bool) -> El {
    let who = match (agent.is_empty(), model.is_empty() || narrow) {
        (true, true) => String::new(),
        (false, true) => agent.to_owned(),
        (true, false) => model.to_owned(),
        (false, false) => format!("{agent} \u{00b7} {model}"),
    };
    let mut line = row().key("line").w_full().max_w(session_view::style::dock_w() - 2.0 * session_view::style::DOCK_SIDE).h(BAR_H).center_y().gap(12.0);
    line = line.child(text(who).font(META).color(p.muted).shrink().min_w(0.0).truncate_fade_width(0.0).grow(1.0));
    if let Some(u) = usage {
        line = line.child(usage_cluster(p, u, narrow));
    }
    let hide = move |_: &mut App, press: PointerPress, tx: &mut Tx| {
        let menu = PopupMenu::new().item(PopupItem::new("hide", t!("rune.statusBar.hide")));
        tx.popup_menu(menu, press, |s: &mut App, picked, _: &mut Tx| {
            if picked.is_some() {
                crate::session::composer::status_bar::set(s, false);
            }
        });
    };
    col().key("status-bar").w_full().center().px(session_view::style::DOCK_SIDE).pb(4.0).child(line).on_secondary_press(hide)
}

/// The gauge and the figures: `42k / 200k (21 %)`, then the cost. Pressing it opens the Context tab.
fn usage_cluster(p: &Pal, u: Summary, narrow: bool) -> El {
    let percent = u.percent.unwrap_or(0).min(100);
    let ink = match percent {
        CRIT.. => p.danger,
        WARN.. => p.warning,
        _ => p.muted,
    };
    let compact = |n: u64| format_number(n as f64, &NumberFormat { notation: Some(NumberNotation::Compact), ..Default::default() });
    let figures = match (narrow, u.limit, u.percent) {
        (true, _, Some(pc)) => format!("{pc} %"),
        (true, _, None) => compact(u.total),
        (false, Some(limit), Some(pc)) => format!("{} / {} ({pc} %)", compact(u.total), compact(limit)),
        (false, _, _) => compact(u.total),
    };
    let tip = if percent >= WARN { t!("rune.statusBar.tipHigh") } else { t!("rune.statusBar.tip") };
    let mut cluster = row()
        .key("usage")
        .role("button")
        .label(tip)
        .help(tip)
        .h(BAR_H)
        .px(6.0)
        .gap(8.0)
        .center_y()
        .radius(opencode_ui::style::r(6.0))
        .hover(p.hover)
        .press(p.pressed)
        .on_press(toggle_context_panel);
    if u.percent.is_some() && !narrow {
        let fill = el().w(GAUGE_W * percent as f32 / 100.0).h(GAUGE_H).radius(GAUGE_H / 2.0).fill(ink);
        cluster = cluster.child(row().key("gauge").w(GAUGE_W).h(GAUGE_H).radius(GAUGE_H / 2.0).fill(p.layer3).child(fill));
    }
    cluster = cluster.child(text(figures).font(META).color(ink));
    if u.show_cost && !narrow {
        let cost = format_number(u.cost, &NumberFormat { style: Some(NumberStyle::Currency), ..Default::default() });
        cluster = cluster.child(text("\u{00b7}").font(META).color(p.faint)).child(text(cost).font(META).color(p.muted));
    }
    cluster
}
