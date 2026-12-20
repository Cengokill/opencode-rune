// What's New after an update, adapted from Desktop's (`whats-new-machine.ts`) to Cengokill's fork:
// the notes come from the fork's published GitHub releases, not opencode.ai's changelog, which
// only knows the official builds. At startup an unchanged version, a local build or disabled
// release notes show nothing (the last two only remember the version). Otherwise the notes of the
// releases since the version seen last load, or this version's alone on a first run, so
// installing a release shows its notes once. It only moves forward, so results match on the phase.

const whatsnew = {};

// Bounds the releases request, so a stalled connection never opens a dialog mid-session.
whatsnew.TIMEOUT = 15;

// Newest first; drafts are never listed without a token.
whatsnew.RELEASES_URL = "https://api.github.com/repos/Cengokill/opencode-rune/releases?per_page=20";

// At most this many releases in one dialog, after skipping several versions.
whatsnew.MAX_RELEASES = 5;

const DONE = Object.freeze({ status: "done" });

// The dialog (Last update and after an update): closed, the notes loading (opened from a menu),
// the notes, or why there are none. One request at a time: opening it again while the notes load
// waits for that request, and an answer that arrives once it is no longer loading is dropped.
whatsnew.CLOSED = Object.freeze({ status: "closed" });

whatsnew.show = function (state, event) {
    if (event.type === "closed") {
        return [whatsnew.CLOSED, [{ type: "redraw" }]];
    }
    if (event.type === "after-update") {
        return [{ status: "ready", content: event.content }, [{ type: "open-dialog" }, { type: "redraw" }]];
    }
    if (event.type === "requested") {
        if (state.status === "loading") {
            return [state, [{ type: "open-dialog" }]];
        }
        return [{ status: "loading" }, [{ type: "fetch-notes" }, { type: "open-dialog" }, { type: "redraw" }]];
    }
    if (state.status !== "loading") {
        return [state, []];
    }
    if (event.type === "notes.loaded" && event.content.releases.length > 0) {
        return [{ status: "ready", content: event.content }, [{ type: "redraw" }]];
    }
    return [{ status: "failed" }, [{ type: "redraw" }]];
};

// `published`: a build that names a release (`App.Channel` other than `local`).
whatsnew.init = function (input) {
    const version = input.version;
    if (!version || input.previousVersion === version) {
        return [DONE, []];
    }
    if (!input.published || !input.enabled) {
        return [DONE, [{ type: "mark-seen", version }]];
    }
    return [
        { status: "loading", version },
        [{ type: "load", previousVersion: input.previousVersion, version, timeout: whatsnew.TIMEOUT }],
    ];
};

whatsnew.transition = function (state, event) {
    if (state.status === "done") {
        return [state, []];
    }
    // A failed or abandoned load leaves the release unseen, so the next start tries again.
    if (event.type === "load.failed" || event.type === "load.timed-out" || event.type === "disposed") {
        return [DONE, [{ type: "abort-load" }]];
    }
    const seen = [{ type: "abort-load" }, { type: "mark-seen", version: state.version }];
    const content = event.type === "loaded" ? event.content : null;
    if (!content || !Array.isArray(content.releases) || content.releases.length === 0) {
        return [DONE, seen];
    }
    seen.push({ type: "open", content });
    return [DONE, seen];
};

// A trimmed, non-empty string.
function text(value) {
    if (typeof value !== "string") {
        return null;
    }
    const trimmed = value.trim();
    return trimmed === "" ? null : trimmed;
}

function stripV(value) {
    return value.startsWith("v") || value.startsWith("V") ? value.slice(1) : value;
}

// `v2026.12.5-2` as [2026, 12, 5, 2]; null for anything not made of numbers, as `github.rs` reads tags.
whatsnew.parse = function (value) {
    const v = text(value);
    if (!v) {
        return null;
    }
    const parts = [];
    for (const piece of stripV(v).split(/[.-]/)) {
        if (piece === "") {
            continue;
        }
        if (!/^\d+$/.test(piece)) {
            return null;
        }
        parts.push(Number(piece));
    }
    return parts.length > 0 ? parts : null;
};

// -1, 0 or 1 as `a` is older than, the same as or newer than `b`; missing parts count as 0.
whatsnew.compare = function (a, b) {
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
        const x = a[i] || 0;
        const y = b[i] || 0;
        if (x !== y) {
            return x < y ? -1 : 1;
        }
    }
    return 0;
};

const LANG = /<!--\s*lang:([A-Za-z]+)\s*-->/g;

// The body's part in `locale`: the notes may hold one block per language, each opened by
// `<!-- lang:fr -->` or `<!-- lang:en -->` and running to the next one. French shows the `fr`
// block; every other language shows `en`, or the first block when there is no `en`. A body
// without blocks shows whole; with blocks, text before the first one is not shown.
whatsnew.localized = function (body, locale) {
    const want = locale.toLowerCase().startsWith("fr") ? "fr" : "en";
    const marks = [...body.matchAll(LANG)];
    if (marks.length === 0) {
        return body;
    }
    const blocks = {};
    marks.forEach((m, i) => {
        const start = m.index + m[0].length;
        const end = i + 1 < marks.length ? marks[i + 1].index : body.length;
        blocks[m[1].toLowerCase()] = body.slice(start, end);
    });
    if (blocks[want] != null || blocks.en != null) {
        return blocks[want] != null ? blocks[want] : blocks.en;
    }
    // Only other languages: the first block, never the raw body with every language in it.
    return blocks[marks[0][1].toLowerCase()];
};

// The notes as the dialog draws them: without pictures (`<img>` tags, Markdown images) or HTML
// comments, which it has no room for, and without the blank lines they leave.
whatsnew.clean = function (body) {
    const out = body
        .replace(/\r\n/g, "\n")
        .replace(/<!--[\s\S]*?-->/g, "")
        .replace(/<img[^>]*>/g, "")
        .replace(/!\[[^\]]*\]\([^)]*\)/g, "")
        .replace(/\n[ \t]+\n/g, "\n\n")
        .replace(/\n{3,}/g, "\n\n");
    return text(out) || "";
};

// The published releases from `current` back to just after `previous`, newest first, at most
// `MAX_RELEASES`. Without `previous`, `current`'s alone. With `latest`, a `current` no release
// names (a local build) shows the newest release instead.
whatsnew.releases = function (json, current, previous, locale, latest) {
    if (!Array.isArray(json)) {
        return [];
    }
    const now = whatsnew.parse(current);
    const before = whatsnew.parse(previous);
    const list = [];
    for (const item of json) {
        if (item === null || typeof item !== "object" || item.draft === true || item.prerelease === true) {
            continue;
        }
        const tag = text(item.tag_name);
        const version = whatsnew.parse(tag);
        const body = text(item.body);
        if (!tag || !version || !body) {
            continue;
        }
        const notes = whatsnew.clean(whatsnew.localized(body, locale));
        if (notes === "") {
            continue;
        }
        list.push({ version, release: { tag, version: stripV(tag), title: text(item.name) || tag, body: notes } });
    }
    list.sort((a, b) => whatsnew.compare(b.version, a.version));
    const out = [];
    for (const entry of list) {
        const fits = now ? whatsnew.compare(entry.version, now) <= 0 : false;
        const after = before
            ? whatsnew.compare(entry.version, before) > 0
            : now != null && whatsnew.compare(entry.version, now) === 0;
        if (fits && after && out.length < whatsnew.MAX_RELEASES) {
            out.push(entry.release);
        }
    }
    if (out.length === 0 && latest && list.length > 0) {
        out.push(list[0].release);
    }
    return out;
};

module.exports = whatsnew;
