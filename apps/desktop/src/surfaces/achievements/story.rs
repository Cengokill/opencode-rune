//! Scenes and the Storybook story of the achievements page (`--scene achievements`).

use opencode_feature_achievements::{Branch, Meter, Record, find};

use crate::stories::{Story, Trigger, replay, stage};
use crate::{App, Route};

const VARIANTS: &[(&str, usize)] = &[("Under way", 0), ("First launch", 1), ("Locked", 2), ("Workshop", 3)];

const KEYS: &[Trigger] = &[replay(open)];

const EARNED: &[&str] = &[
    "hello", "palette", "projet", "image", "fichier", "modele", "jauge", "compact", "fork", "undo", "redo", "nom", "export",
    "outil", "permission", "virage", "pierre", "revue", "terminal", "bang", "vert", "reglages", "theme", "cameleon", "dj",
    "tour", "touriste", "logo", "briques", "pensees", "curieux", "hibou",
];

fn show(s: &mut App, branch: Branch, earned: &[&str], chosen: &str) {
    crate::scenes::open_scene(s);
    s.finish_stream();
    crate::scenes::side_tabs(s);
    *s.route = Route::Achievements;
    let counts = [(Meter::Shortcuts, 7), (Meter::Projects, 3), (Meter::Compactions, 2), (Meter::Themes, 6), (Meter::Tabs, 8), (Meter::BrickScore, 640)];
    let record = Record::sample(earned, if earned.is_empty() { &[] } else { &counts }, *s.now_ms);
    let st = s.kernel.slots.get_mut(&super::ACHIEVEMENTS);
    *st = super::State { branch, chosen: find(chosen).map_or_else(Default::default, super::Chosen::Node), sample: Some(record), ..super::State::default() };
}

fn setup_default(s: &mut App) {
    show(s, Branch::Context, EARNED, "compact3");
}

fn setup_first(s: &mut App) {
    show(s, Branch::Start, &[], "hello");
}

fn setup_locked(s: &mut App) {
    show(s, Branch::Agents, EARNED, "but1");
}

fn setup_workshop(s: &mut App) {
    show(s, Branch::Workshop, EARNED, "theme10");
}

fn setup_toast(s: &mut App) {
    setup_default(s);
    super::announce::say(s, &["modele", "compact"], &[]);
}

fn setup_toast_last(s: &mut App) {
    setup_default(s);
    super::announce::say(s, &["theme10"], &["theme10"]);
}

fn setup_toast_several(s: &mut App) {
    setup_default(s);
    super::announce::say(s, &["hello", "palette", "projet", "terminal"], &[]);
}

fn open(s: &mut App, _play: &mut rune::Play<'_, App>) {
    match *s.fixture_run.variant {
        1 => setup_first(s),
        2 => setup_locked(s),
        3 => setup_workshop(s),
        _ => setup_default(s),
    }
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story {
        path: "Shell/Achievements",
        scene: |s| {
            setup_default(s);
            stage(s, |s, p| super::view::page(s, p, [980.0, 640.0]));
        },
        knobs: &[],
        keys: KEYS,
        variants: VARIANTS,
    },
]);

rune_register::register!(crate::scenes::SCENE_LIST: crate::scenes::Scene = [
    ("achievements", setup_default),
    ("achievements-first", setup_first),
    ("achievements-locked", setup_locked),
    ("achievements-workshop", setup_workshop),
    ("achievements-toast", setup_toast),
    ("achievements-toast-last", setup_toast_last),
    ("achievements-toast-several", setup_toast_several),
]);
