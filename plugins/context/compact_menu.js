const ui = require("@opencode/ui");
const analyze = require("./analyze");
const { tr } = require("./i18n");

const CHOICES = Object.freeze(["auto", "95", "90", "80", "70", "60", "50"]);
const RESERVE_SHARE = 0.15;
const RESERVE_MIN = 16000;
const LABEL = Object.freeze({ size: 12, weight: "regular", lineHeight: 16, tracking: -0.02 });

function bufferFor(choice) {
    if (choice === "auto") return null;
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

function ceilingFor(window, buffer) {
    let tokens;
    if (buffer == null || buffer === "") {
        tokens = undefined;
    } else if (typeof buffer === "number") {
        tokens = buffer;
    } else {
        tokens = Math.round((window * Number.parseFloat(String(buffer))) / 100);
    }
    if (tokens != null && !Number.isNaN(tokens) && tokens < window) return window - tokens;
    const reserve = Math.max(Math.floor(window * RESERVE_SHARE), window >= 2 * RESERVE_MIN ? RESERVE_MIN : 0);
    return window - reserve;
}

function choiceFromCeiling(trigger, limit) {
    if (!trigger || !limit) return "auto";
    const auto = ceilingFor(limit, undefined);
    if (Math.abs(trigger - auto) <= Math.max(800, limit * 0.015)) return "auto";
    const pct = Math.round((trigger / limit) * 100);
    for (let i = 0; i < CHOICES.length; i++) {
        const choice = CHOICES[i];
        if (choice !== "auto" && Math.abs(pct - Number(choice)) <= 1) return choice;
    }
    return null;
}

function step(slot, ev) {
    if (ev.type === "open") {
        if (slot && slot.sid === ev.sid && slot.kind !== "idle") return slot;
        return { kind: "loading", sid: ev.sid, auto: true, buffer: undefined, rev: slot && slot.sid === ev.sid ? slot.rev : 0 };
    }
    if (!slot || slot.sid !== ev.sid) return slot;
    if (ev.type === "answer") {
        if (slot.kind === "saving") return slot;
        return { kind: ev.known ? "ready" : "inferred", sid: ev.sid, auto: ev.auto !== false, buffer: ev.buffer, rev: slot.rev + 1 };
    }
    if (ev.type === "pick") {
        return {
            kind: "saving",
            sid: ev.sid,
            auto: ev.auto,
            buffer: ev.buffer,
            rev: slot.rev + 1,
            previous: { kind: slot.kind, auto: slot.auto, buffer: slot.buffer },
        };
    }
    if (ev.type === "ok") {
        if (slot.kind !== "saving") return slot;
        return { kind: "ready", sid: ev.sid, auto: slot.auto, buffer: slot.buffer, rev: slot.rev + 1 };
    }
    if (ev.type === "fail") {
        if (slot.kind !== "saving" || !slot.previous) return slot;
        return { kind: slot.previous.kind === "saving" ? "ready" : slot.previous.kind, sid: ev.sid, auto: slot.previous.auto, buffer: slot.previous.buffer, rev: slot.rev + 1 };
    }
    return slot;
}

function apply(env, ev) {
    env.compactSlot = step(env.compactSlot, ev);
}

function readAnswer(res) {
    if (!res || !res.ok || !res.json) return null;
    const data = res.json.data != null ? res.json.data : res.json;
    if (!data || typeof data !== "object") return null;
    if (typeof data.window === "object") return null;
    if (data.auto == null && data.buffer == null && typeof data.window !== "number" && typeof data.ceiling !== "number") return null;
    return data;
}

function ensure(env, sid) {
    const next = step(env.compactSlot, { type: "open", sid });
    if (next === env.compactSlot) return next;
    env.compactSlot = next;
    task.spawn(async () => {
        let data = null;
        try {
            const res = await env.Server.RequestAsync("GET", `/api/session/${sid}/context/usage`, null, { timeout: 8 });
            data = readAnswer(res);
        } catch (_e) {
            data = null;
        }
        const cur = env.compactSlot;
        if (!cur || cur.sid !== sid) return;
        apply(env, { type: "answer", sid, known: !!data, auto: data ? data.auto : true, buffer: data ? data.buffer : undefined });
        env.refresh();
    });
    return env.compactSlot;
}

function reloadUsage(env, sid) {
    if (env.state && env.state.db) analyze.retry(env.state.db, sid);
    if (env.usageDb) analyze.retry(env.usageDb, sid);
}

function send(env, sid, body) {
    task.spawn(async () => {
        let answer = null;
        try {
            answer = await env.Server.RequestAsync("PATCH", "/api/experimental/config", body);
        } catch (_e) {
            answer = null;
        }
        const cur = env.compactSlot;
        if (!cur || cur.sid !== sid) return;
        if (!answer || !answer.ok) {
            apply(env, { type: "fail", sid });
            if (env.Toast) env.Toast.Error(tr("compact.failed"));
        } else {
            apply(env, { type: "ok", sid });
            reloadUsage(env, sid);
        }
        env.refresh();
    });
}

function pick(env, sid, choice) {
    const slot = env.compactSlot;
    if (slot && slot.kind === "saving") return;
    apply(env, { type: "pick", sid, auto: true, buffer: bufferFor(choice) });
    env.refresh();
    send(env, sid, { compactionBuffer: bufferFor(choice), compactionAuto: true });
}

function toggle(env, sid, on) {
    const slot = env.compactSlot;
    if (slot && slot.kind === "saving") return;
    apply(env, { type: "pick", sid, auto: on, buffer: slot ? slot.buffer : undefined });
    env.refresh();
    send(env, sid, { compactionAuto: on });
}

function selected(slot, snap) {
    if (slot && (slot.kind === "ready" || slot.kind === "saving") && (slot.buffer != null || slot.kind === "ready")) {
        return choiceFor(slot.buffer);
    }
    return choiceFromCeiling(snap.compactionTrigger, snap.limit);
}

function chip(env, view, sid, choice, window, current) {
    const on = choice === current;
    const label = choice === "auto" ? tr("compact.auto") : `${choice} %`;
    const at = choice === "auto" ? ceilingFor(window, undefined) : Math.round((window * Number(choice)) / 100);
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
            onPress: view.Handler(() => pick(env, sid, choice)),
        },
        [
            ui.text(label, { ...LABEL, weight: on ? "medium" : "regular", color: on ? "text-chrome" : "text-muted", noWrap: true }),
            ui.text(analyze.fmtTok(at), { size: 11, weight: "regular", lineHeight: 14, tabular: true, color: "text-faint", noWrap: true }),
        ]
    );
}

function stamp(env, sid) {
    const slot = env.compactSlot;
    if (!slot || slot.sid !== sid) return "0";
    return `${slot.kind}:${slot.rev}:${slot.auto ? 1 : 0}:${slot.buffer == null ? "" : slot.buffer}`;
}

function section(env, view, sid, snap) {
    if (!sid || !snap.limit || snap.limit <= 0 || snap.source !== "server") return null;
    const slot = ensure(env, sid);
    const on = !slot || slot.auto !== false;
    const nodes = [
        ui.row({ w: "full", align: "center", justify: "between", gap: 8 }, [
            ui.text(tr(on ? "compact.on" : "compact.off"), { ...LABEL, color: "text-chrome", truncate: true, shrink: true, grow: 1, minW: 0 }),
            ui.row(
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
                    onPress: view.Handler(() => toggle(env, sid, !on)),
                },
                [ui.text(tr(on ? "compact.disable" : "compact.enable"), { ...LABEL, color: "text-chrome", noWrap: true })]
            ),
        ]),
    ];
    if (on) {
        const current = selected(slot, snap);
        const chips = [];
        for (let i = 0; i < CHOICES.length; i++) chips.push(chip(env, view, sid, CHOICES[i], snap.limit, current));
        nodes.push(ui.text(tr("compact.at"), { ...LABEL, color: "text-muted" }));
        nodes.push(ui.row({ key: "ctx-compact", w: "full", gap: 4, wrap: true }, chips));
        nodes.push(ui.text(tr("compact.hint"), { ...LABEL, color: "text-faint", wrap: true, w: "full" }));
    }
    return ui.col({ key: "ctx-compact-menu", w: "full", gap: 8 }, nodes);
}

module.exports = { stamp, section };
