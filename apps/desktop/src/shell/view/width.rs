//! The conversation's width (Rune's own): a slider over each conversation sets one width for all
//! of them (`timelineExtra.width`, over the three Settings presets), and a table wider than the
//! column folds the side panel away and widens the column to fit it (`timelineExtra.autoTables`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::time::Duration;

use opencode_kit::model::{Message, Part};
use opencode_ui::palette::{Pal, kit};
use rune::{El, TextStyle, Tx, row, text};
use rune_kit::{ControlSize, Slider};

use crate::{App, Route, settings};

/// The narrowest column the slider reaches.
const MIN: f32 = 320.0;
/// A table cell's padding, both sides, and the widest a column's text counts for (longer cells wrap).
const CELL_PAD: f32 = 24.0;
const CELL_MAX: f32 = 360.0;
/// How many of the newest replies are looked at for a table.
const RECENT: usize = 8;
/// How long the note on a held slider stays, in seconds.
const NOTE_S: f64 = 4.0;
/// The room the column leaves of the page: `--container-session`'s 24 pt sides.
const SIDES: f32 = 48.0;

thread_local! {
    /// The slider's value while it is dragged, saved when it lets go.
    static DRAG: Cell<Option<f32>> = const { Cell::new(None) };
    /// Until when the slider says that a table holds it; 0 when it does not.
    static HELD_UNTIL: Cell<f64> = const { Cell::new(0.0) };
    /// The conversation whose side panel a table folded away, to put it back after.
    static FOLDED: RefCell<Option<String>> = const { RefCell::new(None) };
    /// The widest table of a reply's text, by the text's hash.
    static MEMO: RefCell<HashMap<u64, f32>> = RefCell::new(HashMap::new());
}

/// The widest the column goes: the page less its sides.
pub fn max_content() -> f32 {
    (rune::memo::layout_with("panel", |r| r[2]).unwrap_or(1200.0) - SIDES).max(MIN + 8.0)
}

/// The narrowest the slider goes while a table widens the column: the table's width, within the
/// slider's range. Lower values would not change the column.
fn table_floor(need: Option<f32>, max: f32) -> Option<f32> {
    need.map(|need| need.min(max))
}

/// What a slider move to `v` keeps, and whether a table held it. A held move never widens the chosen
/// width: it keeps `chosen`, or comes down to the floor.
fn drag_value(v: f32, chosen: f32, floor: Option<f32>) -> (f32, bool) {
    match floor {
        Some(floor) if v < floor => (chosen.min(floor), true),
        _ => (v, false),
    }
}

/// The width saved, or the Settings preset's.
fn chosen(s: &App) -> f32 {
    s.settings.width_extra.custom.unwrap_or_else(|| s.settings.timeline_width.width().content()).clamp(MIN, max_content())
}

/// The column the slider or the Settings preset asks for.
pub fn base(s: &App) -> f32 {
    DRAG.get().or(s.settings.width_extra.custom).unwrap_or_else(|| s.settings.timeline_width.width().content()).clamp(MIN, max_content())
}

/// The column this frame: the chosen width, or the width of the widest table in the newest replies.
pub fn content(s: &App) -> f32 {
    let base = base(s);
    match table_need(s) {
        Some(need) if need > base => need.min(max_content()),
        _ => base,
    }
}

/// The widest table of the newest replies of the conversation shown, in points; none when wide tables
/// don't widen the column or there is none.
fn table_need(s: &App) -> Option<f32> {
    if !s.settings.width_extra.auto_tables {
        return None;
    }
    let Route::Session { id, .. } = &*s.route else { return None };
    let shown = s.displayed_session(id)?;
    let t = rune::Tracked::untracked(&s.transcripts).get(shown)?;
    t.messages
        .iter()
        .rev()
        .filter_map(|m| match m {
            Message::Assistant(a) => Some(a),
            _ => None,
        })
        .take(RECENT)
        .flat_map(|a| a.parts.iter())
        .filter_map(|p| match p {
            Part::Text { text } if text.with_str(|t| t.contains('|')) => Some(text.with_str(widest_table)),
            _ => None,
        })
        .reduce(f32::max)
        .filter(|w| *w > 0.0)
}

/// The width of the widest markdown table in `text`, cached by the text.
fn widest_table(text: &str) -> f32 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    let key = h.finish();
    if let Some(w) = MEMO.with(|m| m.borrow().get(&key).copied()) {
        return w;
    }
    let w = tables(text).into_iter().fold(0.0, f32::max);
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 512 {
            m.clear();
        }
        m.insert(key, w);
    });
    w
}

/// Each table of `text` at the width its widest cells ask for.
fn tables(text: &str) -> Vec<f32> {
    let lines: Vec<&str> = text.lines().collect();
    let font = TextStyle::new(14.0, 440.0).lh(22.0);
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if !is_row(lines[i]) || !is_rule(lines[i + 1]) {
            i += 1;
            continue;
        }
        let mut cols: Vec<f32> = Vec::new();
        let mut j = i;
        while j < lines.len() && is_row(lines[j]) {
            if j != i + 1 {
                for (c, cell) in cells(lines[j]).enumerate() {
                    let w = rune::text::measure(&plain(cell), &[], font, None).0.min(CELL_MAX);
                    match cols.get_mut(c) {
                        Some(x) => *x = x.max(w),
                        None => cols.push(w),
                    }
                }
            }
            j += 1;
        }
        out.push(cols.iter().map(|w| w + CELL_PAD).sum());
        i = j;
    }
    out
}

fn is_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// The separator line under a table's header (`|---|:-:|`).
fn is_rule(line: &str) -> bool {
    is_row(line) && cells(line).all(|c| !c.trim().is_empty() && c.trim().chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

fn cells(line: &str) -> impl Iterator<Item = &str> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    t.strip_suffix('|').unwrap_or(t).split('|')
}

/// A cell's words without the markdown around them.
fn plain(cell: &str) -> String {
    cell.trim().replace("**", "").replace(['`', '*'], "")
}

/// The slider over a conversation: its width in points, shared by every conversation.
pub fn control(s: &App, p: &Pal, id: &str) -> El {
    let max = max_content();
    let floor = table_floor(table_need(s), max);
    let slider = Slider::new("conversation-width", base(s).max(floor.unwrap_or(MIN)).min(max))
        .range(MIN..=max)
        .step(8.0)
        .label(opencode_i18n::t!("rune.session.width"))
        .hide_label()
        .control_size(ControlSize::Small)
        .width(84.0)
        .on_change_tx(|s: &mut App, v: f32, done: bool, tx: &mut Tx| {
            tx.instant();
            let (v, held) = drag_value(v, chosen(s), table_floor(table_need(s), max_content()));
            HELD_UNTIL.set(if held { *s.clock + NOTE_S } else { 0.0 });
            if held {
                tx.wake_after(Duration::from_secs_f64(NOTE_S));
            }
            if done {
                DRAG.set(None);
                settings::change_settings(s, |x| x.width_extra.custom = Some(v));
            } else {
                DRAG.set(Some(v));
            }
        })
        .build(&kit(p));
    // Left of the header's actions (the context ring, its count, the panel toggle), whatever they are now:
    // the header ends 10 from the page's edge, and the pill stands 10 short of the actions.
    let right = 10.0 + rune::memo::layout_with(&format!("header-actions-{id}"), |r| r[2]).unwrap_or(112.0) + 10.0;
    let pill = row()
        .key("conversation-width")
        .role("group")
        .label(opencode_i18n::t!("rune.session.width"))
        .help(opencode_i18n::t!("rune.session.width"))
        .h(30.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(15.0)
        .box_shadow(Pal::ring_in(p.border_muted))
        .child(text("↔").color(p.icon_muted).font(TextStyle::new(13.0, 440.0).lh(16.0)).a11y_hidden())
        .child(slider);
    // Opaque under the glass, so a message passing behind it does not show through.
    let pill = opencode_ui::style::capsule_glass(pill, false).fill(p.bg_base);
    let note = (floor.is_some() && HELD_UNTIL.get() > *s.clock).then(|| {
        row()
            .key("conversation-width-note")
            .role("status")
            .pin(None, Some(34.0), Some(0.0), None)
            .px(8.0)
            .py(4.0)
            .radius(6.0)
            .fill(rune::Color::BLACK)
            .child(text(opencode_i18n::t!("rune.session.widthHeld")).font(TextStyle::new(12.0, 440.0).lh(16.0)).color(rune::Color::WHITE).nowrap())
    });
    // The reply's time (issue #7) sits just left of the slider, in the same pinned row, and the
    // session's total (issue #13) left of that.
    row()
        .key("conversation-controls")
        .pin(None, Some(9.0), Some(right), None)
        .h(30.0)
        .gap(8.0)
        .center_y()
        .children(super::session::timer::total::compactions_pill(s, p, id))
        .children(super::session::timer::total::pill(s, p, id))
        .children(super::session::timer::pill(s, p, id))
        .child(pill)
        .children(note)
}

/// A table wider than the column folds the side panel away, and the panel comes back when the
/// table is gone or another conversation shows. Runs every tick; true when it toggled the panel.
pub fn auto_fold(s: &mut App, tx: &mut Tx) -> bool {
    // The held slider's note leaves once its time is up.
    let expired = HELD_UNTIL.get() > 0.0 && HELD_UNTIL.get() <= *s.clock;
    if expired {
        HELD_UNTIL.set(0.0);
    }
    let sid = match &*s.route {
        Route::Session { id, .. } => Some(id.clone()),
        _ => None,
    };
    let wide = sid.is_some() && table_need(s).is_some_and(|need| need > base(s));
    let folded = FOLDED.with(|f| f.borrow().clone());
    match (folded, wide) {
        // Only a panel that was open is folded, and so only that one comes back.
        (None, true) if s.side_open() => {
            FOLDED.with(|f| *f.borrow_mut() = sid);
            s.toggle_side_region(tx);
            true
        }
        (Some(was), wide) if !wide || sid.as_deref() != Some(was.as_str()) => {
            FOLDED.with(|f| *f.borrow_mut() = None);
            if !s.side_open() && !s.narrow() {
                s.toggle_side_region(tx);
                return true;
            }
            expired
        }
        _ => expired,
    }
}

#[cfg(test)]
#[path = "width_tests.rs"]
mod tests;
