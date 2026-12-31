//! The composer's split button: a sparkle that rewrites the draft and a chevron that picks the
//! level. The sparkle turns into a spinner that cancels while the model answers, then into an undo
//! that puts the original back.

use opencode_i18n::t;
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::popup::{self, Align, Item, Menu, PopupHost};
use opencode_ui::style::activity_ring_sized;
use rune::{El, Icon, MotionIntent, Spring, Tx, el, icon, row};

use crate::machine::{State, rewritable};
use crate::prompt::Level;
use crate::{RewriteHost, pick, press};

const MENU_KEY: &str = "rewrite-levels";
const MAIN: f32 = 28.0;
const CHEVRON: f32 = 14.0;

/// The room the split button takes in the toolbar.
pub const WIDTH: f32 = MAIN + CHEVRON;

const SPARKLE: Icon = Icon {
    name: "outline-sparkle",
    view: 16.0,
    body: r#"<path d="M7 2L8.4 5.6L12 7L8.4 8.4L7 12L5.6 8.4L2 7L5.6 5.6L7 2Z" stroke="currentColor" stroke-linejoin="round"/><path d="M12.5 10.5V14.5M10.5 12.5H14.5" stroke="currentColor" stroke-linecap="square"/>"#,
};

const UNDO: Icon = Icon {
    name: "outline-undo",
    view: 16.0,
    body: r#"<path d="M5.5 3L2.5 6L5.5 9" stroke="currentColor" stroke-linecap="square"/><path d="M3 6H9.5C11.9853 6 14 8.0147 14 10.5C14 12.9853 11.9853 13 9.5 13H6" stroke="currentColor" stroke-linecap="square"/>"#,
};

const DOWN: Icon = Icon {
    name: "outline-rewrite-chevron",
    view: 16.0,
    body: r#"<path d="M4.5 6.5L8 10L11.5 6.5" stroke="currentColor" stroke-linecap="square"/>"#,
};

fn title(level: Level) -> &'static str {
    match level {
        Level::Low => t!("rune.composer.rewrite.level.low"),
        Level::Medium => t!("rune.composer.rewrite.level.medium"),
        Level::High => t!("rune.composer.rewrite.level.high"),
    }
}

fn explain(level: Level) -> &'static str {
    match level {
        Level::Low => t!("rune.composer.rewrite.level.low.help"),
        Level::Medium => t!("rune.composer.rewrite.level.medium.help"),
        Level::High => t!("rune.composer.rewrite.level.high.help"),
    }
}

fn button(p: &Pal, width: f32) -> El {
    el().role("button")
        .size(width, 28.0)
        .radius(6.0)
        .center()
        .motion(Spring::NONE)
        .motion_intent(MotionIntent::CUT)
        .preserve_focus_on_press(true)
        .tab_index(-1)
        .focus_inset(p)
}

fn active<H: RewriteHost + 'static>(p: &Pal, label: &'static str, glyph: &'static Icon) -> El {
    button(p, MAIN)
        .label_static(label)
        .help(label)
        .help_above()
        .hover(p.hover)
        .press(p.pressed)
        .on_press(|s: &mut H, tx: &mut Tx| press(s, tx))
        .child(icon(glyph, 16.0).color(p.icon_muted).motion(Spring::NONE))
}

/// The split button for the shown draft. Both halves are grey while there is nothing to rewrite.
pub fn toolbar<H: RewriteHost + PopupHost + 'static>(host: &H, p: &Pal) -> El {
    let key = host.rewrite_key();
    let shown = key.as_deref();
    let ready = shown.is_some() && rewritable(&host.rewrite_draft().text);
    let (main, menu) = match host.rewrite().state() {
        State::Rewriting(pending) if shown == Some(pending.key.as_str()) => {
            let label = t!("rune.composer.rewrite.cancel");
            let main = button(p, MAIN)
                .label_static(label)
                .help(label)
                .help_above()
                .fill(p.layer2)
                .hover(p.hover)
                .on_press(|s: &mut H, tx: &mut Tx| press(s, tx))
                .child(activity_ring_sized(p, 14.0));
            (main, false)
        }
        State::Rewritten { key: k, .. } if shown == Some(k.as_str()) => (active::<H>(p, t!("rune.composer.rewrite.restore"), &UNDO), true),
        _ if ready => (active::<H>(p, t!("rune.composer.rewrite"), &SPARKLE), true),
        _ => {
            let main = button(p, MAIN)
                .label_static(t!("rune.composer.rewrite"))
                .opacity(0.4)
                .disabled(true)
                .focusable(false)
                .child(icon(&SPARKLE, 16.0).color(p.icon_muted).motion(Spring::NONE));
            (main, false)
        }
    };
    let chevron = button(p, CHEVRON)
        .key(MENU_KEY)
        .label_static(t!("rune.composer.rewrite.levels"))
        .child(icon(&DOWN, 12.0).color(p.icon_muted).motion(Spring::NONE));
    let chevron = if menu {
        let chevron = chevron
            .hover(p.hover)
            .press(p.pressed)
            .expanded(host.popup().open_at(MENU_KEY));
        popup::menu_button::<H>(chevron, MENU_KEY, open_levels)
    } else {
        chevron.opacity(0.4).disabled(true).focusable(false)
    };
    row().key("rewrite-slot").size(WIDTH, 28.0).child(main.key("rewrite")).child(chevron)
}

fn open_levels<H: RewriteHost + PopupHost + 'static>(s: &mut H, tx: &mut Tx) {
    let chosen = s.rewrite().level();
    let mut menu = Menu::new(t!("rune.composer.rewrite.levels")).above().align(Align::End).gap(6.0);
    for level in Level::ALL {
        menu = menu.item(Item::new(level.name(), title(level)).help(explain(level)).checked(level == chosen));
    }
    popup::open(s, menu, MENU_KEY, tx, |s: &mut H, picked, tx| {
        if let Some(level) = picked.and_then(Level::parse) {
            pick(s, level, tx);
        }
    });
}
