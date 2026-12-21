//! Cengokill's fork: the side tab sections' additions (the held prompt's fork preview, issue #10,
//! and the active tab's glass capsule).

use super::*;

/// Records section `id`'s block, the drop zone [`crate::session::timeline::lift`] reads.
pub(super) fn track_block(node: El, id: &str) -> El {
    let layout_key = format!("block:{id}");
    node.on_layout_tx(move |s: &mut App, r: [f32; 4], tx: &mut Tx| {
        tx.live_only();
        s.kernel.slots.untracked(&LIVE).rects.borrow_mut().insert(layout_key.clone(), r);
    })
}

/// The fork a held prompt would make (issue #10), as a row at the end of its own section while the
/// lifted copy hovers that section's block: the fork mark and the prompt's first line, ringed in the accent colour.
pub(super) fn lift_row(s: &App, p: &Pal, words: &str) -> El {
    let title = words.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_owned();
    let font = super::super::section_head::row_font(p, false);
    rune::row()
        .key("sec-lift-preview")
        .role("tab")
        .label(title.clone())
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(8.0)
        .center_y()
        .radius(opencode_ui::style::r(6.0))
        .fill(p.accent.alpha(0.12))
        .box_shadow(Pal::ring_in(p.accent.alpha(0.6)))
        .motion(GLIDE)
        .transition(super::block_transition(*s.appearance_state.reduced_motion))
        .child(el().size(16.0, 16.0).center().child(icon(&ic::BRANCH, 16.0).color(p.accent)))
        .child(
            rune::row()
                .key("title")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(28.0)
                .center_y()
                .child(
                    text(title)
                        .font(font)
                        .color(p.text)
                        .grow(1.0)
                        .shrink()
                        .a11y_hidden()
                        .dir(rune::Direction::Auto)
                        .truncate_fade_width(super::super::section_head::FADE / font.size),
                ),
        )
}

/// The active tab's pill as a glass capsule with a halo while liquid glass is on.
pub(super) fn glass_active(pill: El, active: bool, uid: &str) -> El {
    if !active {
        return pill;
    }
    opencode_ui::style::glass_halo(opencode_ui::style::capsule_glass(pill, true), &format!("sec-glass-{uid}"), opencode_ui::style::r(6.0))
}
