//! The composer toolbar's rewrite button: a sparkle that rewrites the draft, a spinner while the
//! model answers, and an undo that puts the original back.

use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::style::activity_ring_sized;
use rune::{El, Icon, MotionIntent, Spring, Tx, el, icon};

use crate::machine::{State, long_enough};
use crate::{RewriteHost, press};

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

/// The button before Send, beside the mic. It is grey while the draft is too short and while the
/// model answers, when it shows a spinner.
pub fn toolbar<H: RewriteHost + 'static>(host: &H, p: &Pal) -> El {
    let still = Spring::NONE;
    let b = el()
        .key("rewrite")
        .role("button")
        .size(28.0, 28.0)
        .radius(6.0)
        .center()
        .motion(still)
        .motion_intent(MotionIntent::CUT)
        .preserve_focus_on_press(true)
        .tab_index(-1)
        .focus_inset(p);
    let b = match host.rewrite().state() {
        State::Rewriting { .. } => b
            .label_static(opencode_i18n::t!("rune.composer.rewrite.working"))
            .fill(p.layer2)
            .child(activity_ring_sized(p, 14.0)),
        State::Rewritten { .. } => b
            .label_static(opencode_i18n::t!("rune.composer.rewrite.restore"))
            .help(opencode_i18n::t!("rune.composer.rewrite.restore"))
            .help_above()
            .hover(p.hover)
            .press(p.pressed)
            .on_press_tx(|s: &mut H, tx: &mut Tx| press(s, tx))
            .child(icon(&UNDO, 16.0).color(p.icon_muted).motion(still)),
        State::Idle if long_enough(&host.rewrite_draft().text) => b
            .label_static(opencode_i18n::t!("rune.composer.rewrite"))
            .help(opencode_i18n::t!("rune.composer.rewrite"))
            .help_above()
            .hover(p.hover)
            .press(p.pressed)
            .on_press_tx(|s: &mut H, tx: &mut Tx| press(s, tx))
            .child(icon(&SPARKLE, 16.0).color(p.icon_muted).motion(still)),
        State::Idle => b
            .label_static(opencode_i18n::t!("rune.composer.rewrite"))
            .opacity(0.4)
            .disabled(true)
            .focusable(false)
            .child(icon(&SPARKLE, 16.0).color(p.icon_muted).motion(still)),
    };
    // Its slot rides the composer's edge on the panel's spring; the button's own swap lands at once.
    el().key("rewrite-slot").size(28.0, 28.0).child(b)
}
