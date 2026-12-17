//! Storybook stage for the seasonal activity indicators (`Components/Seasonal indicators`): the
//! ring and the four illustrations at 14 and 16 pt, in colour, monochrome and at rest. Keys 1-4
//! pin the app's look to one event's date; the `seasonal` scene opens busy rows on 24 December.

use opencode_ui::seasonal::{Event, Look, Motion, glyph};
use opencode_ui::style::busy_glyph;
use rune::{El, col, row, text};

use crate::App;
use crate::appearance::seasonal::pin;
use crate::palette::{Pal, kit, pal};
use crate::stories::{Story, Trigger, stage};
use crate::view::UI;

const KEYS: &[Trigger] = &[
    Trigger { key: '0', label: "Ordinary day", run: |s, _| pin(s, Look::Standard) },
    Trigger { key: '1', label: "1 April", run: |s, _| pin_date(s, 2027, 4, 1) },
    Trigger { key: '2', label: "Easter 2027", run: |s, _| pin_date(s, 2027, 3, 28) },
    Trigger { key: '3', label: "31 October", run: |s, _| pin_date(s, 2027, 10, 31) },
    Trigger { key: '4', label: "24 December", run: |s, _| pin_date(s, 2027, 12, 24) },
];

fn pin_date(s: &mut App, year: i32, month: u32, day: u32) {
    let look = Look::on(s.settings.seasonal, year, month, day);
    pin(s, look);
}

fn specimen(dark: bool) -> El {
    let p = pal(dark);
    let cell = |child: El| row().w(56.0).h(52.0).center().child(child);
    let line = |name: &'static str, glyphs: [El; 5]| {
        let name = row().w(72.0).child(text(name).font(UI).color(p.muted));
        row().gap(10.0).center_y().child(name).children(glyphs.map(cell))
    };
    let ring = || busy_glyph(&kit(&p), 14.0);
    let mut list = col().key(if dark { "seasonal-dark" } else { "seasonal-light" }).padding(14.0).gap(6.0).radius(12.0).fill(p.bg_base);
    list = list.child(line("Ring", [ring(), busy_glyph(&kit(&p), 16.0), ring(), ring(), ring()]));
    for (name, event) in [("Fish", Event::Fish), ("Bell", Event::Bell), ("Pumpkin", Event::Pumpkin), ("Gift", Event::Gift)] {
        let at = |size, mono, motion| glyph(event, size, dark, mono, motion);
        list = list.child(line(
            name,
            [
                at(14.0, None, Motion::Loop),
                at(16.0, None, Motion::Loop),
                at(14.0, Some(p.muted), Motion::Loop),
                at(14.0, None, Motion::Still),
                at(48.0, None, Motion::Loop),
            ],
        ));
    }
    list
}

fn view(_: &App, _: &Pal) -> El {
    row().key("story-seasonal").gap(20.0).items_start().child(specimen(true)).child(specimen(false))
}

fn open_busy_gift(s: &mut App) {
    crate::scenes::open_scene(s);
    s.finish_stream();
    crate::scenes::side_tabs(s);
    s.running.extend([crate::fixture_ids::THIRD, crate::fixture_ids::SIXTH].map(String::from));
    pin_date(s, 2027, 12, 24);
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story { path: "Components/Seasonal indicators", scene: |s| stage(s, view), knobs: &[], keys: KEYS, variants: &[] },
]);

rune_register::register!(crate::scenes::SCENE_LIST: crate::scenes::Scene = [("seasonal", open_busy_gift)]);
