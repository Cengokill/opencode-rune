--!strict
-- What's New after an update, adapted from Desktop's (`whats-new-machine.ts`) to this fork: the
-- notes come from the fork's published GitHub releases, not opencode.ai's changelog, which only
-- knows the official builds. At startup an unchanged version, a local build or disabled release
-- notes show nothing (the last two only remember the version). Otherwise the notes of the
-- releases since the version seen last load, or this version's alone on a first run, so
-- installing a release shows its notes once. It only moves forward, so results match on the phase.

local whatsnew = {}

-- Bounds the releases request, so a stalled connection never opens a dialog mid-session.
whatsnew.TIMEOUT = 15

-- Newest first; drafts are never listed without a token.
whatsnew.RELEASES_URL = "https://api.github.com/repos/Cengokill/opencode-rune/releases?per_page=20"

-- At most this many releases in one dialog, after skipping several versions.
whatsnew.MAX_RELEASES = 5

-- One release's notes, in the interface's language, and its version as the app writes it.
export type Release = { tag: string, version: string, title: string, body: string }

export type Content = { version: string, releases: { Release } }

export type Init = {
    version: string?,
    previousVersion: string?,
    enabled: boolean,
    -- A build that names a release (`App.Channel` other than `local`).
    published: boolean,
}

export type State = { status: "loading", version: string } | { status: "done" }

export type Event =
    { type: "loaded", content: Content? }
    | { type: "load.failed" }
    | { type: "load.timed-out" }
    | { type: "disabled" }
    | { type: "disposed" }

export type Effect =
    { type: "load", previousVersion: string?, version: string, timeout: number }
    | { type: "abort-load" }
    | { type: "mark-seen", version: string }
    | { type: "open", content: Content }

-- The dialog (Last update and after an update): closed, the notes loading (opened from a menu),
-- the notes, or why there are none. One request at a time: opening it again while the notes load
-- waits for that request, and an answer that arrives once it is no longer loading is dropped.
export type Shown = { status: "closed" } | { status: "loading" } | { status: "ready", content: Content } | { status: "failed" }

export type ShownEvent =
    { type: "requested" }
    | { type: "notes.loaded", content: Content }
    | { type: "notes.failed" }
    | { type: "after-update", content: Content }
    | { type: "closed" }

export type ShownEffect = { type: "fetch-notes" } | { type: "open-dialog" } | { type: "redraw" }

whatsnew.CLOSED = { status = "closed" } :: Shown

function whatsnew.show(state: Shown, event: ShownEvent): (Shown, { ShownEffect })
    if event.type == "closed" then
        return whatsnew.CLOSED, { { type = "redraw" } }
    elseif event.type == "after-update" then
        return { status = "ready", content = event.content }, { { type = "open-dialog" }, { type = "redraw" } }
    elseif event.type == "requested" then
        if state.status == "loading" then
            return state, { { type = "open-dialog" } }
        end
        return { status = "loading" }, { { type = "fetch-notes" }, { type = "open-dialog" }, { type = "redraw" } }
    end
    if state.status ~= "loading" then
        return state, {}
    end
    if event.type == "notes.loaded" and #event.content.releases > 0 then
        return { status = "ready", content = event.content }, { { type = "redraw" } }
    end
    return { status = "failed" }, { { type = "redraw" } }
end

local DONE: State = { status = "done" }

function whatsnew.init(input: Init): (State, { Effect })
    local version = input.version
    if not version or input.previousVersion == version then
        return DONE, {}
    end
    if not input.published or not input.enabled then
        return DONE, { { type = "mark-seen", version = version } }
    end
    return { status = "loading", version = version },
        { { type = "load", previousVersion = input.previousVersion, version = version, timeout = whatsnew.TIMEOUT } }
end

function whatsnew.transition(state: State, event: Event): (State, { Effect })
    if state.status == "done" then
        return state, {}
    end
    -- A failed or abandoned load leaves the release unseen, so the next start tries again.
    if event.type == "load.failed" or event.type == "load.timed-out" or event.type == "disposed" then
        return DONE, { { type = "abort-load" } }
    end
    local seen: { Effect } = { { type = "abort-load" }, { type = "mark-seen", version = state.version } }
    local content = if event.type == "loaded" then event.content else nil
    if not content or #content.releases == 0 then
        return DONE, seen
    end
    table.insert(seen, { type = "open", content = content })
    return DONE, seen
end

-- A trimmed, non-empty string.
local function text(value: any): string?
    if type(value) ~= "string" then
        return nil
    end
    local trimmed = string.match(value, "^%s*(.-)%s*$") :: string
    return if trimmed == "" then nil else trimmed
end

-- `v2026.12.5-2` as { 2026, 12, 5, 2 }; nil for anything not made of numbers, as `github.rs` reads tags.
function whatsnew.parse(value: string?): { number }?
    local v = text(value)
    if not v then
        return nil
    end
    if string.sub(v, 1, 1) == "v" or string.sub(v, 1, 1) == "V" then
        v = string.sub(v, 2)
    end
    local parts = {}
    for piece in string.gmatch(v, "[^%.%-]+") do
        local n = tonumber(piece)
        if not n or n < 0 or n ~= math.floor(n) then
            return nil
        end
        table.insert(parts, n)
    end
    return if #parts > 0 then parts else nil
end

-- -1, 0 or 1 as `a` is older than, the same as or newer than `b`; missing parts count as 0.
function whatsnew.compare(a: { number }, b: { number }): number
    for i = 1, math.max(#a, #b) do
        local x, y = a[i] or 0, b[i] or 0
        if x ~= y then
            return if x < y then -1 else 1
        end
    end
    return 0
end

-- The body's part in `locale`: the notes may hold one block per language, each opened by
-- `<!-- lang:fr -->` or `<!-- lang:en -->` and running to the next one. French shows the `fr`
-- block; every other language shows `en`, or the first block when there is no `en`. A body
-- without blocks shows whole; with blocks, text before the first one is not shown.
function whatsnew.localized(body: string, locale: string): string
    local want = if string.sub(string.lower(locale), 1, 2) == "fr" then "fr" else "en"
    local blocks: { [string]: string } = {}
    local found = false
    local at = 1
    while true do
        local s, e, lang = string.find(body, "<!%-%-%s*lang:(%a+)%s*%-%->", at)
        if not s then
            break
        end
        found = true
        local next = string.find(body, "<!%-%-%s*lang:%a+%s*%-%->", (e :: number) + 1)
        blocks[string.lower(lang :: string)] = string.sub(body, (e :: number) + 1, if next then next - 1 else #body)
        at = (e :: number) + 1
    end
    if not found then
        return body
    end
    if blocks[want] or blocks.en then
        return (blocks[want] or blocks.en) :: string
    end
    -- Only other languages: the first block, never the raw body with every language in it.
    local first = string.match(body, "<!%-%-%s*lang:(%a+)%s*%-%->") :: string
    return blocks[string.lower(first)] or body
end

-- The notes as the dialog draws them: without pictures (`<img>` tags, Markdown images) or HTML
-- comments, which it has no room for, and without the blank lines they leave.
function whatsnew.clean(body: string): string
    local out = string.gsub(body, "\r\n", "\n")
    out = string.gsub(out, "<!%-%-.-%-%->", "")
    out = string.gsub(out, "<img[^>]*>", "")
    out = string.gsub(out, "!%[[^%]]*%]%([^%)]*%)", "")
    out = string.gsub(out, "\n[ \t]+\n", "\n\n")
    out = string.gsub(out, "\n\n\n+", "\n\n")
    return text(out) or ""
end

-- The published releases from `current` back to just after `previous`, newest first, at most
-- `MAX_RELEASES`. Without `previous`, `current`'s alone. With `latest`, a `current` no release
-- names (a local build) shows the newest release instead.
function whatsnew.releases(json: any, current: string, previous: string?, locale: string, latest: boolean?): { Release }
    if type(json) ~= "table" then
        return {}
    end
    local now, before = whatsnew.parse(current), whatsnew.parse(previous)
    local list: { { version: { number }, release: Release } } = {}
    for _, item in json do
        if type(item) ~= "table" or item.draft == true or item.prerelease == true then
            continue
        end
        local tag = text(item.tag_name)
        local version = whatsnew.parse(tag)
        local body = text(item.body)
        if not tag or not version or not body then
            continue
        end
        local notes = whatsnew.clean(whatsnew.localized(body, locale))
        if notes == "" then
            continue
        end
        local plain = if string.sub(tag, 1, 1) == "v" or string.sub(tag, 1, 1) == "V" then string.sub(tag, 2) else tag
        table.insert(list, { version = version, release = { tag = tag, version = plain, title = text(item.name) or tag, body = notes } })
    end
    table.sort(list, function(a, b)
        return whatsnew.compare(a.version, b.version) > 0
    end)
    local out: { Release } = {}
    for _, entry in list do
        local fits = if now then whatsnew.compare(entry.version, now) <= 0 else false
        local after = if before then whatsnew.compare(entry.version, before) > 0 else (now ~= nil and whatsnew.compare(entry.version, now) == 0)
        if fits and after and #out < whatsnew.MAX_RELEASES then
            table.insert(out, entry.release)
        end
    end
    if #out == 0 and latest and list[1] then
        table.insert(out, list[1].release)
    end
    return out
end

return whatsnew
