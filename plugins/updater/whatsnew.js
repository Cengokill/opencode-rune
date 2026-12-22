// What's New after an update, adapted from Desktop's (`whats-new-machine.ts`) to Cengokill's fork:
// the notes are those of the fork's releases, built into the app (`notes.js`) so they read without
// a network. At startup an unchanged version, a local build or disabled release notes show nothing
// (the last two only remember the version). Otherwise the notes of the releases since the version
// seen last show, or this version's alone on a first run, so installing a release shows its notes
// once.

const whatsnew = {};

// At most this many releases in one dialog, after skipping several versions.
whatsnew.MAX_RELEASES = 5;

// The dialog (Last update and after an update): closed, the notes, or that there are none.
whatsnew.CLOSED = Object.freeze({ status: "closed" });

whatsnew.show = function (state, event) {
    if (event.type === "closed") {
        return [whatsnew.CLOSED, [{ type: "redraw" }]];
    }
    const next = event.content.releases.length > 0 ? { status: "ready", content: event.content } : { status: "failed" };
    return [next, [{ type: "open-dialog" }, { type: "redraw" }]];
};

// What a start does. `published`: a build that names a release (`App.Channel` other than
// `local`). `notes()` gives the built-in releases, read only when they may show.
whatsnew.startup = function (input, notes) {
    const version = input.version;
    if (!version || input.previousVersion === version) {
        return [];
    }
    const effects = [{ type: "mark-seen", version }];
    if (input.published && input.enabled) {
        const releases = whatsnew.releases(notes(), version, input.previousVersion, input.locale, false);
        if (releases.length > 0) {
            effects.push({ type: "open", content: { version: releases[0].version, releases } });
        }
    }
    return effects;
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
