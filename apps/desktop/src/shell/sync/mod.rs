//! Export and import of whole conversations, from the buttons above Home's list.
//!
//! One explicit state machine: `Idle`, then `Exporting`, or `Reading` (files read and compared
//! with the server's sessions on a worker), then `Review` (the dialog listing new, unchanged and
//! continued conversations), then `Applying`, then back to `Idle`. Anything else is refused.

mod bar;
mod dialog;
mod plan;
mod source;

use std::path::{Path, PathBuf};

use opencode_i18n::t;
use opencode_kernel::{Feature, KernelBuilder, OverlayRegistration, Slot};
use opencode_kit::client::Server;
use rune::{FileDialogOptions, Tx};

use crate::App;
use plan::{Item, Kind};

pub(crate) use bar::{BAR_H, bar};

pub(crate) static SYNC: Slot<State> = Slot::new();

const OVERLAY_ID: &str = "sync.review";

#[derive(Default)]
pub(crate) struct State {
    phase: Phase,
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Exporting,
    Reading,
    Review(Review),
    Applying { done: usize, total: usize },
}

struct Review {
    items: Vec<Item>,
    unreadable: Vec<String>,
}

pub struct SyncFeature;

impl Feature<App> for SyncFeature {
    fn id(&self) -> &'static str {
        "feature.conversation_sync"
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&SYNC);
        builder.register_overlay(
            OverlayRegistration::<App>::new(OVERLAY_ID)
                .with_render(crate::overlays::layer::ACTION_DIALOG, |s, cx| {
                    let p = crate::palette::pal(s.dark(cx));
                    dialog::view(s, &p, cx)
                })
                .with_dismiss(|s, _| cancel(s)),
        );
    }
}

fn idle(s: &App) -> bool {
    matches!(s.kernel.slots.get(&SYNC).phase, Phase::Idle)
}

fn set(s: &mut App, phase: Phase) {
    s.kernel.slots.get_mut(&SYNC).phase = phase;
}

fn server(s: &App) -> Option<Server> {
    let key = (*crate::servers::runtime::active(s)).clone();
    crate::plugin_host::services::session_peer::live_server(s, &key)
}

fn fail(s: &mut App, title: &str, why: &str) {
    crate::status_toast::fail(s, title, why);
}

/// Export: every session of the server, one file each, into a dated folder in Downloads.
pub(crate) fn export_all(s: &mut App) {
    if !idle(s) {
        return;
    }
    let Some(server) = server(s) else { return fail(s, t!("rune.sync.export.failed"), t!("rune.sync.noServer")) };
    set(s, Phase::Exporting);
    let deliver = s.deliverer();
    let dir = source::export_dir();
    let spawned = rune::task::spawn("sync-export", move || {
        let result = export(&server, &dir);
        deliver(Box::new(move |s: &mut App, _: &mut Tx| exported(s, result, &dir)));
    });
    if let Err(e) = spawned {
        set(s, Phase::Idle);
        fail(s, t!("rune.sync.export.failed"), &e.to_string());
    }
}

fn export(server: &Server, dir: &PathBuf) -> Result<(usize, Vec<String>), String> {
    let ids = opencode_kit::async_task::block_on_fast(server.session_ids()).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (mut written, mut failed) = (0, Vec::new());
    for id in ids {
        let saved = opencode_kit::async_task::block_on_fast(server.export_session(&id)).map_err(|e| e.to_string()).and_then(|(name, json)| {
            let stem = name.strip_suffix(".json").unwrap_or(&name);
            let tail: String = id.chars().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect();
            std::fs::write(dir.join(format!("{stem}-{tail}.json")), json).map_err(|e| e.to_string())
        });
        match saved {
            Ok(()) => written += 1,
            Err(why) => failed.push(format!("{id}: {why}")),
        }
    }
    Ok((written, failed))
}

fn exported(s: &mut App, result: Result<(usize, Vec<String>), String>, dir: &Path) {
    set(s, Phase::Idle);
    match result {
        Err(why) => fail(s, t!("rune.sync.export.failed"), &why),
        Ok((0, failed)) => fail(s, t!("rune.sync.export.failed"), failed.first().map_or(t!("rune.sync.export.none"), String::as_str)),
        Ok((n, failed)) => {
            let done = t!("rune.sync.export.done", count = n, folder = dir.display().to_string());
            crate::status_toast::succeed(s, t!("rune.sync.export.title"), &done);
            if let Some(first) = failed.first() {
                fail(s, t!("rune.sync.export.partial"), first);
            }
        }
    }
}

/// Import, files: the Windows picker takes one or several `.json` files.
pub(crate) fn pick_files(s: &mut App, tx: &mut Tx) {
    if !idle(s) {
        return;
    }
    let options = FileDialogOptions { title: t!("rune.sync.pick.files").into(), directory: Some(source::downloads()), ..Default::default() }
        .filter("Conversations", &["json"]);
    tx.open_files(options, |s: &mut App, picked, _| match picked {
        Ok(Some(paths)) if !paths.is_empty() => read(s, paths),
        Ok(_) => {}
        Err(e) => fail(s, t!("rune.sync.import.failed"), &format!("{e:?}")),
    });
}

/// Import, folder: every `.json` file directly in the chosen folder.
pub(crate) fn pick_folder(s: &mut App, tx: &mut Tx) {
    if !idle(s) {
        return;
    }
    let options = FileDialogOptions { title: t!("rune.sync.pick.folder").into(), directory: Some(source::downloads()), ..Default::default() };
    tx.open_folder(options, |s: &mut App, picked, _| match picked {
        Ok(Some(path)) => read(s, vec![path]),
        Ok(None) => {}
        Err(e) => fail(s, t!("rune.sync.import.failed"), &format!("{e:?}")),
    });
}

fn read(s: &mut App, choice: Vec<PathBuf>) {
    // The picker answers later: another run may have started while it was open.
    if !idle(s) {
        return;
    }
    let Some(server) = server(s) else { return fail(s, t!("rune.sync.import.failed"), t!("rune.sync.noServer")) };
    set(s, Phase::Reading);
    let deliver = s.deliverer();
    let spawned = rune::task::spawn("sync-read", move || {
        let mut docs = Vec::new();
        let mut unreadable = Vec::new();
        for file in source::expand(&choice) {
            match source::read(&file) {
                Ok(doc) => docs.push(doc),
                Err(why) => unreadable.push(why),
            }
        }
        let (items, failed) = plan::classify(&server, docs);
        unreadable.extend(failed);
        deliver(Box::new(move |s: &mut App, _: &mut Tx| read_done(s, items, unreadable)));
    });
    if let Err(e) = spawned {
        set(s, Phase::Idle);
        fail(s, t!("rune.sync.import.failed"), &e.to_string());
    }
}

fn read_done(s: &mut App, items: Vec<Item>, unreadable: Vec<String>) {
    match items {
        items if items.is_empty() => {
            set(s, Phase::Idle);
            fail(s, t!("rune.sync.import.none"), unreadable.first().map_or(t!("rune.sync.import.noneHint"), String::as_str));
        }
        items => set(s, Phase::Review(Review { items, unreadable })),
    }
}

fn toggle(s: &mut App, id: &str) {
    if let Phase::Review(review) = &mut s.kernel.slots.get_mut(&SYNC).phase
        && let Some(item) = review.items.iter_mut().find(|i| i.id == id && i.kind != Kind::Same)
    {
        item.checked = !item.checked;
    }
}

fn cancel(s: &mut App) {
    if matches!(s.kernel.slots.get(&SYNC).phase, Phase::Review(_)) {
        set(s, Phase::Idle);
    }
}

fn confirm(s: &mut App) {
    let Phase::Review(review) = std::mem::take(&mut s.kernel.slots.get_mut(&SYNC).phase) else { return };
    let total = review.items.iter().filter(|i| i.checked && i.kind != Kind::Same).count();
    let Some(server) = server(s) else {
        set(s, Phase::Idle);
        return fail(s, t!("rune.sync.import.failed"), t!("rune.sync.noServer"));
    };
    if total == 0 {
        return set(s, Phase::Idle);
    }
    set(s, Phase::Applying { done: 0, total });
    let deliver = s.deliverer();
    let spawned = rune::task::spawn("sync-import", move || {
        let tick = s_progress(&deliver);
        let (imported, failed) = plan::apply(&server, &review.items, tick);
        deliver(Box::new(move |s: &mut App, _: &mut Tx| imported_done(s, imported, failed)));
    });
    if let Err(e) = spawned {
        set(s, Phase::Idle);
        fail(s, t!("rune.sync.import.failed"), &e.to_string());
    }
}

fn s_progress<'a>(deliver: &'a (impl Fn(crate::jobs::Apply) + Send + 'static)) -> impl FnMut(usize, usize) + 'a {
    move |done, total| deliver(Box::new(move |s: &mut App, _: &mut Tx| set(s, Phase::Applying { done, total })))
}

fn imported_done(s: &mut App, imported: usize, failed: Vec<String>) {
    set(s, Phase::Idle);
    if imported > 0 {
        crate::status_toast::succeed(s, t!("rune.sync.import.title"), t!("rune.sync.import.done", count = imported));
    }
    if let Some(first) = failed.first() {
        fail(s, t!("rune.sync.import.partial"), &format!("{} ({})", first, failed.len()));
    }
}
