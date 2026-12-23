const ui = require("@opencode/ui");
const palette = require("./palette");
const analyze = require("./analyze");
const { tr } = require("./i18n");

const SHUT = Object.freeze({ kind: "shut" });
const LINE = Object.freeze({ size: 13, weight: "regular", lineHeight: 16, tracking: -0.04 });
const SMALL = Object.freeze({ size: 12, weight: "regular", lineHeight: 16, tracking: -0.02 });
const PREVIEW = 8;

function stepMenu(state, ev) {
    const cur = state && state.kind === "open" ? state : SHUT;
    if (ev.type === "reset") return SHUT;
    if (ev.type === "more") {
        if (cur.kind !== "open" || cur.id !== ev.id) return cur;
        return { kind: "open", id: cur.id, all: true };
    }
    if (ev.type === "toggle") {
        if (cur.kind === "open" && cur.id === ev.id) return SHUT;
        return { kind: "open", id: ev.id, all: false };
    }
    return cur;
}

function dbOf(env) {
    if (env.state && env.state.db) return env.state.db;
    if (!env.usageDb) env.usageDb = Object.create(null);
    return env.usageDb;
}

function applyMenu(env, ev) {
    env.usageMenu = stepMenu(env.usageMenu, ev);
    env.refresh();
}

function tokOf(snap, bucket) {
    const scaled = snap.measured > 0 && snap.reconcile.kind !== "mismatch";
    return scaled ? bucket.displayTok : bucket.estTok;
}

function fmtTok(env, n) {
    const abs = Math.abs(n || 0);
    const sign = n < 0 ? "-" : "";
    if (abs >= 1000000) return sign + env.I18n.Number(abs / 1000000, { maxFraction: 1 }) + "M";
    if (abs >= 1000) return sign + env.I18n.Number(abs / 1000, { maxFraction: 1 }) + "k";
    return sign + env.I18n.Number(Math.round(abs));
}

function pctOf(env, tok, limit) {
    if (!limit || limit <= 0) return "—";
    const body = env.I18n.Number((tok / limit) * 100, { maxFraction: 1 });
    return `${body} %`;
}

function endText(value, w, props) {
    return ui.row({ w, justify: "end", align: "center", shrink: false }, [ui.text(value, props)]);
}

function dot(fill, edged) {
    const box = { w: 8, h: 8, radius: 2, fill, shrink: false };
    if (edged) {
        box.border = "border-base";
        box.borderWidth = 0.5;
    }
    return ui.box(box);
}

function rule() {
    return ui.box({ w: "full", h: 1, fill: "border-weak" });
}

function statusCard(key, children) {
    return ui.col(
        { key, w: "full", py: 16, px: 8, center: true, gap: 8 },
        children
    );
}

function segments(snap) {
    const limit = snap.limit && snap.limit > 0 ? snap.limit : 0;
    const denom = limit > 0 ? limit : Math.max(1, snap.measured);
    const segs = [];
    let used = 0;
    for (let i = 0; i < snap.buckets.length; i++) {
        const b = snap.buckets[i];
        const tok = tokOf(snap, b);
        if (tok > 0) {
            segs.push({ cat: b.id, value: tok });
            used += tok;
        }
    }
    if (snap.unattributedTok > 0) {
        segs.push({ cat: "unattributed", value: snap.unattributedTok });
        used += snap.unattributedTok;
    }
    segs.sort((a, b) => b.value - a.value);
    const trigger = snap.compactionTrigger && snap.compactionTrigger > 0 ? snap.compactionTrigger : limit;
    const free = limit > 0 ? Math.max(0, Math.min(trigger, limit) - Math.min(used, limit)) : Math.max(0, denom - used);
    const reserve = limit > 0 && trigger > 0 && trigger < limit ? limit - trigger : 0;
    return { segs, free, reserve, limit };
}

function barFill(pal, cat) {
    if (cat === "free") return "surface-3";
    if (cat === "reserve" || cat === "unattributed") return "text-faint";
    return palette.cat(pal, cat).dotHex;
}

function buildBar(pal, parts) {
    const nodes = [];
    for (let i = 0; i < parts.segs.length; i++) {
        const seg = parts.segs[i];
        nodes.push(ui.box({ key: `bar-${seg.cat}`, grow: seg.value, h: 6, radius: 2, fill: barFill(pal, seg.cat) }));
    }
    if (parts.reserve > 0) nodes.push(ui.box({ key: "bar-reserve", grow: parts.reserve, h: 6, radius: 2, fill: barFill(pal, "reserve") }));
    if (parts.free > 0) nodes.push(ui.box({ key: "bar-free", grow: parts.free, h: 6, radius: 2, fill: barFill(pal, "free") }));
    if (nodes.length === 0) return ui.box({ w: "full", h: 6, radius: 2, fill: "surface-2" });
    return ui.row({ w: "full", h: 6, gap: 1, align: "center" }, nodes);
}

function categoryRows(env, view, pal, snap, open) {
    const limit = snap.limit && snap.limit > 0 ? snap.limit : 0;
    const rows = [];
    const listed = snap.buckets
        .map((b) => ({ b, tok: tokOf(snap, b) }))
        .filter((x) => x.tok > 0)
        .sort((a, b) => b.tok - a.tok);
    for (let i = 0; i < listed.length; i++) {
        const { b, tok } = listed[i];
        const st = palette.cat(pal, b.id);
        const label = analyze.bucketLabel(env, b, palette.catLabel(env, st), snap.media);
        rows.push(
            ui.row({ key: `cat-${b.id}`, w: "full", h: 24, gap: 8, align: "center" }, [
                dot(st.dotHex),
                ui.text(label, { ...LINE, color: "text-chrome", truncate: true, shrink: true, grow: 1, minW: 0 }),
                endText(fmtTok(env, tok), 56, { ...LINE, tabular: true, color: "text-muted", noWrap: true }),
                endText(pctOf(env, tok, limit), 52, { ...SMALL, tabular: true, color: "text-faint", noWrap: true, help: categoryHelp(env, tok, limit, snap.measured), helpSide: "top" }),
            ])
        );
    }
    if (snap.unattributedTok > 0) {
        const st = palette.cat(pal, "unattributed");
        rows.push(
            ui.row({ key: "cat-unattributed", w: "full", h: 24, gap: 8, align: "center" }, [
                dot(st.dotHex),
                ui.text(palette.catLabel(env, st), { ...LINE, color: "text-chrome", truncate: true, shrink: true, grow: 1, minW: 0 }),
                endText(fmtTok(env, snap.unattributedTok), 56, { ...LINE, tabular: true, color: "text-muted", noWrap: true }),
                endText(pctOf(env, snap.unattributedTok, limit), 52, { ...SMALL, tabular: true, color: "text-faint", noWrap: true, help: categoryHelp(env, snap.unattributedTok, limit, snap.measured), helpSide: "top" }),
            ])
        );
    }
    const parts = segments(snap);
    if (parts.reserve > 0 || parts.free > 0) rows.push(ui.box({ key: "cat-gap", w: "full", h: 6 }));
    if (parts.reserve > 0) {
        rows.push(
            ui.row({ key: "cat-reserve", w: "full", h: 24, gap: 8, align: "center" }, [
                dot("text-faint"),
                ui.text(tr("menu.buffer"), { ...LINE, color: "text-muted", truncate: true, shrink: true, grow: 1, minW: 0 }),
                endText(fmtTok(env, parts.reserve), 56, { ...LINE, tabular: true, color: "text-muted", noWrap: true }),
                endText(pctOf(env, parts.reserve, limit), 52, { ...SMALL, tabular: true, color: "text-faint", noWrap: true, help: categoryHelp(env, parts.reserve, limit, snap.measured), helpSide: "top" }),
            ])
        );
    }
    if (parts.free > 0) {
        rows.push(
            ui.row({ key: "cat-free", w: "full", h: 24, gap: 8, align: "center" }, [
                dot("surface-3", true),
                ui.text(tr("menu.free"), { ...LINE, color: "text-muted", truncate: true, shrink: true, grow: 1, minW: 0 }),
                endText(fmtTok(env, parts.free), 56, { ...LINE, tabular: true, color: "text-muted", noWrap: true }),
                endText(pctOf(env, parts.free, limit), 52, { ...SMALL, tabular: true, color: "text-faint", noWrap: true, help: categoryHelp(env, parts.free, limit, snap.measured), helpSide: "top" }),
            ])
        );
    }
    const groups = listed.filter((x) => x.b.items && x.b.items.length > 0);
    if (groups.length > 0) {
        rows.push(ui.box({ key: "group-gap", w: "full", h: 8 }));
        rows.push(rule());
        for (let i = 0; i < groups.length; i++) {
            const b = groups[i].b;
            const st = palette.cat(pal, b.id);
            const label = analyze.bucketLabel(env, b, palette.catLabel(env, st), snap.media);
            const isOpen = open.kind === "open" && open.id === b.id;
            rows.push(
                ui.row(
                    {
                        key: `grp-${b.id}`,
                        role: "button",
                        w: "full",
                        h: 26,
                        gap: 6,
                        align: "center",
                        radius: 4,
                        hover: "surface-hover",
                        press: "surface-press",
                        hoverTransition: 0.14,
                        onPress: view.Handler(() => applyMenu(env, { type: "toggle", id: b.id })),
                    },
                    [
                        ui.icon(isOpen ? "chevron-down" : "chevron-right", { size: 12, color: "icon-weak" }),
                        ui.text(label, { ...LINE, color: "text-chrome", truncate: true, shrink: true, grow: 1, minW: 0 }),
                        ui.text(env.I18n.Number(b.items.length), { ...SMALL, tabular: true, color: "text-faint", noWrap: true }),
                    ]
                )
            );
            if (isOpen) rows.push(itemList(env, view, b, open.all === true));
        }
    }
    return rows;
}

function itemList(env, view, bucket, all) {
    const list = bucket.items;
    const visible = all ? list : list.slice(0, PREVIEW);
    const extra = Math.max(0, list.length - visible.length);
    const nodes = [];
    for (let i = 0; i < visible.length; i++) {
        const it = visible[i];
        nodes.push(
            ui.row({ key: `it-${bucket.id}-${i}`, w: "full", h: 22, pl: 18, gap: 8, align: "center" }, [
                ui.text(String(it.label || ""), { ...SMALL, color: "text-muted", truncate: true, shrink: true, grow: 1, minW: 0 }),
                endText(fmtTok(env, it.tokens), 52, { ...SMALL, tabular: true, color: "text-faint", noWrap: true }),
            ])
        );
    }
    if (extra > 0) {
        nodes.push(
            ui.row(
                {
                    key: `more-${bucket.id}`,
                    role: "button",
                    w: "full",
                    h: 22,
                    pl: 18,
                    align: "center",
                    radius: 4,
                    hover: "surface-hover",
                    onPress: view.Handler(() => applyMenu(env, { type: "more", id: bucket.id })),
                },
                [ui.text(tr("showMore", { n: extra }), { ...SMALL, color: "text-faint" })]
            )
        );
    }
    return ui.col({ key: `items-${bucket.id}`, w: "full", py: 2 }, nodes);
}

function windowHelp(env, snap) {
    if (!snap.limit) return undefined;
    return tr("menu.help.window", { used: fmtTok(env, snap.measured), limit: fmtTok(env, snap.limit) });
}

function categoryHelp(env, tok, limit, measured) {
    if (!limit) return undefined;
    const share = measured > 0 ? pctOf(env, tok, measured) : "—";
    return tr("menu.help.category", {
        tok: fmtTok(env, tok),
        pct: pctOf(env, tok, limit),
        limit: fmtTok(env, limit),
        share,
        used: fmtTok(env, measured),
    });
}

function headline(env, snap) {
    const pct = snap.usagePct;
    const color = pct != null && pct >= 95 ? "status-danger" : pct != null && pct >= 80 ? "status-warning" : "text-chrome";
    const used = pct != null ? tr("menu.used", { pct: env.I18n.Number(pct / 100, { style: "percent" }) }) : fmtTok(env, snap.measured);
    const right = snap.limit ? `${fmtTok(env, snap.measured)} / ${fmtTok(env, snap.limit)}` : fmtTok(env, snap.measured);
    const help = windowHelp(env, snap);
    return ui.col({ w: "full", gap: 2 }, [
        ui.text(env.I18n.T("tab.title"), { size: 13, weight: "medium", lineHeight: 16, color: "text-chrome" }),
        ui.row({ w: "full", align: "center", justify: "between", gap: 8, help }, [
            ui.text(used, { size: 13, weight: "medium", lineHeight: 16, tabular: true, color, noWrap: true, help }),
            ui.text(right, { ...SMALL, tabular: true, color: "text-muted", noWrap: true, help }),
        ]),
    ]);
}

function footer(env, view, snap, parts) {
    const until = snap.compactionTrigger ? Math.max(0, snap.compactionTrigger - snap.measured) : parts.free;
    const left = until > 0 ? tr("menu.beforeCompact", { tok: fmtTok(env, until) }) : "";
    const compact = ui.row(
        {
            key: "menu-compact",
            role: "button",
            h: 28,
            px: 10,
            center: true,
            radius: 6,
            border: "border-base",
            borderWidth: 0.5,
            hover: "surface-hover",
            press: "surface-press",
            hoverTransition: 0.14,
            shrink: false,
            label: tr("menu.compact"),
            onPress: view.Handler(() => {
                env.Popover.Close();
                if (env.Commands) env.Commands.Run("session.compact");
            }),
        },
        [ui.text(tr("menu.compact"), { ...SMALL, color: "text-chrome", noWrap: true })]
    );
    // The way to the Context tab: the header's compact button and the status bar both open this menu.
    const details = ui.row(
        {
            key: "context-usage-view",
            role: "button",
            w: "full",
            h: 28,
            center: true,
            radius: 6,
            border: "border-base",
            borderWidth: 0.5,
            hover: "surface-hover",
            press: "surface-press",
            hoverTransition: 0.14,
            label: env.I18n.T("usage.view"),
            onPress: view.Handler(() => {
                env.Popover.Close();
                env.Layout.OpenPanel("main");
            }),
        },
        [ui.text(env.I18n.T("usage.view"), { ...SMALL, color: "text-chrome", noWrap: true })]
    );
    const nodes = [
        ui.row({ w: "full", align: "center", justify: "between", gap: 8 }, [
            ui.text(left, { ...SMALL, color: "text-muted", truncate: true, shrink: true, grow: 1, minW: 0 }),
            compact,
        ]),
        details,
    ];
    if (snap.compacted) {
        nodes.push(ui.text(tr("menu.sinceCompact"), { ...SMALL, color: "text-faint" }));
    }
    return ui.col({ w: "full", gap: 6 }, nodes);
}

function body(env, view, pal, snap) {
    if (snap.source === "loading") {
        return [statusCard("menu-loading", [ui.text(tr("reading"), { ...SMALL, color: "text-muted" })])];
    }
    if (snap.source === "error") {
        return [statusCard("menu-error", [
            ui.text(tr("loadFailed"), { ...LINE, color: "text-chrome" }),
            snap.note ? ui.text(snap.note, { ...SMALL, color: "text-faint", wrap: true, w: "full" }) : null,
            ui.row(
                {
                    role: "button",
                    h: 24,
                    px: 10,
                    center: true,
                    radius: 4,
                    fill: "surface-2",
                    hover: "surface-hover",
                    label: tr("retry"),
                    onPress: view.Handler(() => {
                        analyze.retry(dbOf(env), snap.sid);
                        env.refresh();
                    }),
                },
                [ui.text(tr("retry"), { ...SMALL, color: "text-chrome" })]
            ),
        ].filter(Boolean))];
    }
    if (snap.reconcile.kind === "no_request" && snap.baseEstTok <= 0) {
        return [statusCard("menu-empty", [
            ui.text(tr("none"), { ...LINE, color: "text-chrome" }),
            ui.text(tr("noneHint"), { ...SMALL, color: "text-muted", wrap: true, w: "full" }),
        ])];
    }
    const open = env.usageMenu && env.usageMenu.kind === "open" ? env.usageMenu : SHUT;
    const parts = segments(snap);
    const nodes = [buildBar(pal, parts)];
    if (snap.compactionTrigger) {
        nodes.push(
            ui.row({ w: "full", align: "center", justify: "between", gap: 8 }, [
                ui.text(tr("menu.autoCompact"), { ...SMALL, color: "text-muted", shrink: true, truncate: true }),
                ui.text(fmtTok(env, snap.compactionTrigger), { ...SMALL, tabular: true, color: "text-chrome", noWrap: true }),
            ])
        );
        nodes.push(ui.text(tr("menu.autoCompactHelp"), { ...SMALL, color: "text-faint", wrap: true, w: "full" }));
    }
    nodes.push(ui.col({ w: "full", gap: 0 }, categoryRows(env, view, pal, snap, open)));
    nodes.push(rule());
    nodes.push(footer(env, view, snap, parts));
    return nodes;
}

function menu(env, view) {
    const session = env.Sessions.Routed();
    if (session == null) return null;
    const sid = session.id || "";
    if (env.usageMenuSid !== sid) {
        env.usageMenuSid = sid;
        env.usageMenu = stepMenu(env.usageMenu, { type: "reset" });
    }
    const pal = palette.resolve(env.Theme);
    const snap = analyze.load(env, dbOf(env), sid, session);
    return ui.col(
        {
            key: "context-usage-menu",
            role: "list",
            label: env.I18n.T("tab.title"),
            w: 340,
            maxH: 520,
            pad: 14,
            gap: 10,
            radius: 10,
            fill: "surface-1",
            shadow: "floating",
            scrollY: true,
        },
        [headline(env, snap)].concat(body(env, view, pal, snap))
    );
}

module.exports = { menu };
