const ui = require("@opencode/ui");
const analyze = require("./analyze");
const { tr } = require("./i18n");

const CHOICES = Object.freeze(["auto", "95", "90", "80", "70", "60", "50"]);
const RESERVE_SHARE = 0.15;
const RESERVE_MIN = 16000;
const VERIFY_EVERY_S = 0.3;
const VERIFY_TRIES = 14;
const LABEL = Object.freeze({ size: 12, weight: "regular", lineHeight: 16, tracking: -0.02 });

function bufferFor(choice) {
    if (choice === "auto") return "";
    return `${100 - Number(choice)}%`;
}

function choiceFor(buffer) {
    if (buffer == null || buffer === "") return "auto";
    const text = String(buffer);
    for (let i = 0; i < CHOICES.length; i++) {
        const choice = CHOICES[i];
        if (choice !== "auto" && bufferFor(choice) === text) return choice;
    }
    return null;
}

// The threshold the server uses without a `buffer` (`packages/core/src/session/compaction.ts`).
function autoCeiling(window) {
    return window - Math.max(Math.floor(window * RESERVE_SHARE), window >= 2 * RESERVE_MIN ? RESERVE_MIN : 0);
}

// The answer of `GET /api/config` for this session's folder: later documents win, field by field.
function readConfig(res) {
    if (!res || !res.ok || !res.json) return null;
    const entries = Array.isArray(res.json) ? res.json : res.json.data;
    if (!Array.isArray(entries)) return null;
    const out = { auto: true, buffer: undefined };
    for (let i = 0; i < entries.length; i++) {
        const c = entries[i] && entries[i].type === "document" && entries[i].info ? entries[i].info.compaction : null;
        if (!c || typeof c !== "object") continue;
        if (typeof c.auto === "boolean") out.auto = c.auto;
        if (c.buffer != null) out.buffer = c.buffer;
    }
    return out;
}

function same(a, b) {
    return a.auto === b.auto && String(a.buffer == null ? "" : a.buffer) === String(b.buffer == null ? "" : b.buffer);
}

// loading -> ready | unknown; ready -> saving -> verifying -> ready. `unknown` is a server whose
// config can't be read; it has no controls. `saving` and `verifying` show the value asked for.
function step(slot, ev) {
    if (ev.type === "open") {
        if (slot && slot.sid === ev.sid) return slot;
        return { kind: "loading", sid: ev.sid, rev: 0 };
    }
    if (!slot || slot.sid !== ev.sid) return slot;
    const rev = slot.rev + 1;
    if (ev.type === "answer") {
        if (slot.kind !== "loading") return slot;
        if (!ev.value) return { kind: "unknown", sid: ev.sid, rev };
        return { kind: "ready", sid: ev.sid, rev, value: ev.value };
    }
    if (ev.type === "pick") {
        if (slot.kind !== "ready") return slot;
        return { kind: "saving", sid: ev.sid, rev, value: ev.value, previous: slot.value };
    }
    if (ev.type === "fail") {
        if (slot.kind !== "saving") return slot;
        return { kind: "ready", sid: ev.sid, rev, value: slot.previous };
    }
    if (ev.type === "written") {
        if (slot.kind !== "saving") return slot;
        return { kind: "verifying", sid: ev.sid, rev, value: slot.value, previous: slot.previous };
    }
    if (ev.type === "settled") {
        if (slot.kind !== "verifying") return slot;
        return { kind: "ready", sid: ev.sid, rev, value: ev.value || slot.previous };
    }
    return slot;
}

function apply(env, ev) {
    env.compactSlot = step(env.compactSlot, ev);
}

// The session's folder: a project's own config can set another value than the global file.
function scope(env, sid) {
    const session = env.Sessions.Get(sid);
    return { timeout: 8, directory: session ? session.directory : undefined };
}

async function fetchConfig(env, options) {
    try {
        return readConfig(await env.Server.RequestAsync("GET", "/api/config", null, options));
    } catch (_e) {
        return null;
    }
}

function ensure(env, sid) {
    const next = step(env.compactSlot, { type: "open", sid });
    if (next === env.compactSlot) return next;
    env.compactSlot = next;
    const options = scope(env, sid);
    task.spawn(async () => {
        apply(env, { type: "answer", sid, value: await fetchConfig(env, options) });
        env.refresh();
    });
    return env.compactSlot;
}

function reloadUsage(env, sid) {
    if (env.state && env.state.db) analyze.retry(env.state.db, sid);
    if (env.usageDb) analyze.retry(env.usageDb, sid);
}

// The server sees the file change by itself, usually within half a second.
async function settledConfig(env, options, want) {
    let value = null;
    for (let i = 0; i < VERIFY_TRIES; i++) {
        await task.wait(VERIFY_EVERY_S);
        value = await fetchConfig(env, options);
        if (value && same(value, want)) break;
    }
    return value;
}

function change(env, sid, patch) {
    const slot = env.compactSlot;
    if (!slot || slot.sid !== sid || slot.kind !== "ready") return;
    const want = {
        auto: patch.auto,
        buffer: patch.buffer === undefined ? slot.value.buffer : patch.buffer === "" ? undefined : patch.buffer,
    };
    const options = scope(env, sid);
    apply(env, { type: "pick", sid, value: want });
    env.refresh();
    task.spawn(async () => {
        let answer = null;
        try {
            answer = await env.Server.SetCompactionAsync(patch, options);
        } catch (_e) {
            answer = null;
        }
        if (!answer || !answer.ok) {
            apply(env, { type: "fail", sid });
            env.Toast.Error(tr("compact.failed"), answer ? answer.error : undefined);
            env.refresh();
            return;
        }
        apply(env, { type: "written", sid });
        const value = await settledConfig(env, options, want);
        apply(env, { type: "settled", sid, value });
        if (!value || !same(value, want)) env.Toast.Error(tr("compact.failed"), tr("compact.overridden"));
        reloadUsage(env, sid);
        env.refresh();
    });
}

function chip(env, view, sid, choice, window, current) {
    const on = choice === current;
    const label = choice === "auto" ? tr("compact.auto") : `${choice} %`;
    const at = choice === "auto" ? autoCeiling(window) : Math.round((window * Number(choice)) / 100);
    return ui.col(
        {
            key: `ctx-compact-${choice}`,
            role: "button",
            px: 8,
            py: 4,
            gap: 1,
            radius: 8,
            align: "center",
            fill: on ? "surface-3" : "surface-1",
            border: on ? "border-base" : "border-weak",
            borderWidth: 0.5,
            hover: "surface-hover",
            hoverTransition: "instant",
            onPress: view.Handler(() => change(env, sid, { auto: true, buffer: bufferFor(choice) })),
        },
        [
            ui.text(label, { ...LABEL, weight: on ? "medium" : "regular", color: on ? "text-chrome" : "text-muted", noWrap: true }),
            ui.text(analyze.fmtTok(at), { size: 11, weight: "regular", lineHeight: 14, tabular: true, color: "text-faint", noWrap: true }),
        ]
    );
}

function stamp(env, sid) {
    const slot = env.compactSlot;
    return slot && slot.sid === sid ? `${slot.kind}:${slot.rev}` : "0";
}

function toggleButton(env, view, sid, on) {
    return ui.row(
        {
            key: "ctx-compact-switch",
            role: "button",
            h: 24,
            px: 10,
            center: true,
            radius: 6,
            fill: "surface-2",
            hover: "surface-hover",
            hoverTransition: "instant",
            shrink: false,
            onPress: view.Handler(() => change(env, sid, { auto: !on })),
        },
        [ui.text(tr(on ? "compact.disable" : "compact.enable"), { ...LABEL, color: "text-chrome", noWrap: true })]
    );
}

function section(env, view, sid, snap) {
    if (!sid || !snap.limit || snap.limit <= 0 || snap.source !== "server") return null;
    const slot = ensure(env, sid);
    if (!slot.value) return null;
    const on = slot.value.auto;
    const editable = env.Server.IsLocal() && env.Server.CanWrite();
    const head = [ui.text(tr(on ? "compact.on" : "compact.off"), { ...LABEL, color: "text-chrome", truncate: true, shrink: true, grow: 1, minW: 0 })];
    if (editable) head.push(toggleButton(env, view, sid, on));
    const nodes = [ui.row({ w: "full", align: "center", justify: "between", gap: 8 }, head)];
    if (!editable) {
        nodes.push(ui.text(tr("compact.remote"), { ...LABEL, color: "text-faint", wrap: true, w: "full" }));
    } else if (on) {
        const current = choiceFor(slot.value.buffer);
        const chips = [];
        for (let i = 0; i < CHOICES.length; i++) chips.push(chip(env, view, sid, CHOICES[i], snap.limit, current));
        nodes.push(ui.text(tr("compact.at"), { ...LABEL, color: "text-muted" }));
        nodes.push(ui.row({ key: "ctx-compact", w: "full", gap: 4, wrap: true }, chips));
        nodes.push(ui.text(tr("compact.hint"), { ...LABEL, color: "text-faint", wrap: true, w: "full" }));
    }
    return ui.col({ key: "ctx-compact-menu", w: "full", gap: 8 }, nodes);
}

module.exports = { stamp, section };
