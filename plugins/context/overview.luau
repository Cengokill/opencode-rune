--!nonstrict
-- The Context tab's overview, as the Electron app's `overview.tsx`: where the session runs, what
-- fills its context window (read off `GET /api/session/:id/context/usage`) and the share at which
-- automatic compaction starts, which it writes to the config's `compactionBuffer`.

local ui = require("@opencode/ui")

local overview = {}

-- The shares the picker offers; each also shows the size it stands for in this window.
local CHOICES = table.freeze({ "auto", "95", "90", "80", "70", "60", "50" })

local COLORS = table.freeze({
    messages = "status-info",
    tools = "status-warning",
    mcpTools = "status-success",
    skills = "text-faint",
    system = "text-weak",
    mcpInstructions = "text-muted",
    memory = "accent",
    reserve = "border-base",
    free = "surface-2",
})

-- Mirrors the server's default reserve before automatic compaction (core `calculateCeiling`).
local RESERVE_SHARE = 0.15
local RESERVE_MIN = 16000

local function ceilingFor(window: number, buffer): number
    local tokens = nil
    if type(buffer) == "number" then
        tokens = buffer
    elseif type(buffer) == "string" then
        local share = tonumber(string.match(buffer, "^%s*([%d%.]+)%s*%%%s*$"))
        if share then
            tokens = math.round(window * share / 100)
        end
    end
    if tokens and tokens < window then
        return window - tokens
    end
    return window - math.max(math.floor(window * RESERVE_SHARE), if window >= 2 * RESERVE_MIN then RESERVE_MIN else 0)
end

local function thresholdFor(choice: string, window: number): number
    if choice == "auto" then
        return ceilingFor(window, nil)
    end
    return math.round(window * tonumber(choice) / 100)
end

local function bufferFor(choice: string)
    -- Lua has no null to remove the setting with, so Auto writes the default reserve's share.
    if choice == "auto" then
        return `{math.round(RESERVE_SHARE * 100)}%`
    end
    return `{100 - tonumber(choice)}%`
end

local function choiceFor(buffer): string?
    if buffer == nil or buffer == bufferFor("auto") then
        return "auto"
    end
    for _, choice in CHOICES do
        if choice ~= "auto" and bufferFor(choice) == buffer then
            return choice
        end
    end
    return nil
end

-- Every non-empty category, then the compaction reserve and the free space when the window is known.
local function rows(usage, buffer)
    local out = {}
    for _, item in usage.categories do
        if item.tokens > 0 then
            table.insert(out, { id = item.id, tokens = item.tokens })
        end
    end
    if not usage.window or usage.window <= 0 then
        return out
    end
    local ceiling = if usage.auto then ceilingFor(usage.window, buffer) else usage.window
    if usage.auto then
        table.insert(out, { id = "reserve", tokens = math.max(0, usage.window - math.max(ceiling, usage.used)) })
    end
    table.insert(out, { id = "free", tokens = math.max(0, ceiling - usage.used) })
    return out
end

local function heading(text: string)
    return ui.text(text, { size = 13, weight = "medium" :: FontWeight, lineHeight = 19.5, color = "text-strong" })
end

local function line(left, right)
    return ui.row({ w = "full", gap = 8, align = "center" }, { left, ui.spacer(), right })
end

local function small(text: string, color: string?)
    return ui.text(text, { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, tabular = true, color = color or "text-weak", truncate = true })
end

local function read(env, sid: string, session)
    local version = `{session and session.messagesVersion or 0}:{env.state.compactTick or 0}`
    return env.Server:Resource(`/api/session/{sid}/context/usage`, version, false)
end

-- What the changes section shows, nil where the session has no project or the window is narrow.
local function changes(env, view, sid: string, session)
    if not session or not session.projectId or env.Layout:Narrow() then
        return nil
    end
    local I18n = env.I18n
    local sum = env.Diff:Summary(sid)
    if sum.status ~= "loading" and sum.status ~= "ready" then
        return nil
    end
    local body
    if sum.status == "loading" then
        body = small(I18n:T("overview.changes.loading"))
    elseif sum.files == 0 then
        body = small(I18n:T("overview.changes.none"))
    else
        local font = { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, tabular = true }
        body = ui.row({ gap = 8, align = "center" }, {
            ui.text(I18n:T("overview.changes.files", { count = sum.files }), { size = font.size, weight = font.weight, lineHeight = font.lineHeight, color = "text-base" }),
            ui.text(`+{I18n:Number(sum.added)}`, { size = font.size, weight = font.weight, lineHeight = font.lineHeight, tabular = true, color = "status-success" }),
            ui.text(`-{I18n:Number(sum.removed)}`, { size = font.size, weight = font.weight, lineHeight = font.lineHeight, tabular = true, color = "status-danger" }),
        })
    end
    return ui.col({ key = "context-changes", w = "full", gap = 10 }, {
        heading(I18n:T("overview.changes")),
        line(body, ui.row({
            key = "ctx-changes-open",
            role = "button",
            h = 24,
            px = 10,
            radius = 12, border = "border-base",
            align = "center",
            fill = "surface-2",
            hover = "surface-hover",
            hoverTransition = "instant",
            onPress = view:Handler(function()
                env.Layout:OpenPanel("review:changes", { sessionId = sid })
            end),
        }, {
            ui.text(I18n:T("overview.changes.open"), { size = 13, weight = "medium" :: FontWeight, lineHeight = 19.5, color = "text-strong" }),
        })),
    })
end

-- Moves when the usage answer or the changes land, so the memo that builds the overview is built then.
function overview.version(env, sid: string, session): string
    local res = read(env, sid, session)
    local sum = env.Diff:Summary(sid)
    return `{res.status}:{res.generation}:{sum.status}:{sum.files}:{sum.added}:{sum.removed}`
end

function overview.build(env, view, sid: string, session, width: number): ui.Node
    local I18n = env.I18n
    local state = env.state
    local picked = state.compact and state.compact[sid]
    local res = read(env, sid, session)
    -- A new read leaves the overview as it was until its answer lands, not an empty one.
    state.usage = state.usage or {}
    if res.status == "ready" and type(res.json) == "table" and res.json.data ~= nil then
        state.usage[sid] = res.json.data
    end

    local function tokens(value: number): string
        return string.lower(I18n:Number(value, { notation = "compact", maximumFractionDigits = 1 }))
    end
    local function percent(part: number, whole: number): string
        if whole <= 0 then
            return "0 %"
        end
        return `{math.round(part / whole * 1000) / 10} %`
    end

    local host = if env.Server:IsLocal() then I18n:T("overview.environment.local") else (env.Server:Version() or "")
    local environment = ui.col({ key = "context-environment", w = "full", gap = 8 }, {
        heading(I18n:T("overview.environment")),
        small(host, "text-base"),
        small(if session then session.directory else "", "text-weak"),
    })

    local data = state.usage[sid]
    local modified = changes(env, view, sid, session)
    if data == nil then
        return ui.col({ key = "context-overview", w = "full", gap = 24 }, { environment, modified })
    end

    local buffer = data.buffer
    if picked ~= nil then
        buffer = picked.buffer
    end
    local list = rows(data, buffer)
    local total = data.window or data.used
    local window = data.window or 0

    local bar = {}
    for _, row in list do
        if row.id ~= "free" and row.tokens > 0 then
            table.insert(bar, ui.box({ key = `ctx-bar-{row.id}`, grow = row.tokens, h = 6, fill = COLORS[row.id] }))
        end
    end
    local usedFill = 0
    for _, row in list do
        if row.id ~= "free" and row.id ~= "reserve" then
            usedFill += row.tokens
        end
    end
    if window > 0 then
        local rest = math.max(0, total - usedFill)
        if rest > 0 then
            table.insert(bar, ui.box({ key = "ctx-bar-rest", grow = rest, h = 6, fill = COLORS.free }))
        end
    end

    local usedText = if window > 0
        then I18n:T("overview.context.used", { percent = percent(data.used, window) })
        else tokens(data.used)
    local header = line(
        ui.text(usedText, { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, color = "text-strong" }),
        small(if window > 0 then `{tokens(data.used)} / {tokens(window)}` else "")
    )

    local sections = { header, ui.row({ key = "ctx-bar", w = "full", h = 6, gap = 1, radius = 3, clip = true, fill = "surface-2" }, bar) }

    if window > 0 then
        local on = data.auto
        local label = I18n:T(if on then "overview.compact.disable" else "overview.compact.enable")
        table.insert(
            sections,
            ui.row({ key = "ctx-compact-toggle", w = "full", gap = 8, align = "center" }, {
                small(I18n:T(if on then "overview.compact.on" else "overview.compact.off"), "text-base"),
                ui.spacer(),
                ui.row({
                    key = "ctx-compact-switch",
                    role = "button",
                    h = 24,
                    px = 10,
                    radius = 12, border = "border-base",
                    align = "center",
                    fill = "surface-2",
                    hover = "surface-hover",
                    hoverTransition = "instant",
                    onPress = view:Handler(function()
                        local res2 = env.Server:RequestAsync("PATCH", "/api/experimental/config", { compactionAuto = not on })
                        if not res2.ok then
                            env.Toast:Error(I18n:T("overview.compact.failed"))
                        end
                        state.compactTick = (state.compactTick or 0) + 1
                        env.refresh()
                    end),
                }, {
                    ui.text(label, { size = 13, weight = "medium" :: FontWeight, lineHeight = 19.5, color = "text-strong" }),
                }),
            })
        )
    end

    if data.auto and window > 0 then
        local current = if picked ~= nil then picked.choice else choiceFor(data.buffer)
        local chips = {}
        for _, choice in CHOICES do
            local selected = choice == current
            local label = if choice == "auto" then I18n:T("overview.compact.auto") else `{choice} %`
            table.insert(
                chips,
                ui.col({
                    key = `ctx-compact-{choice}`,
                    role = "button",
                    px = 8,
                    py = 4,
                    radius = 10,
                    fill = if selected then "surface-3" else nil,
                    hover = "surface-hover",
                    hoverTransition = "instant",
                    onPress = view:Handler(function()
                        state.compact = state.compact or {}
                        local previous = state.compact[sid]
                        state.compact[sid] = { choice = choice, buffer = bufferFor(choice) }
                        env.refresh()
                        local res2 = env.Server:RequestAsync("PATCH", "/api/experimental/config", { compactionBuffer = bufferFor(choice) })
                        if not res2.ok then
                            state.compact[sid] = previous
                            env.Toast:Error(I18n:T("overview.compact.failed"))
                        end
                        state.compactTick = (state.compactTick or 0) + 1
                        env.refresh()
                    end),
                }, {
                    ui.text(label, { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, color = if selected then "text-strong" else "text-weak" }),
                    ui.text(tokens(thresholdFor(choice, window)), { size = 11, weight = "regular" :: FontWeight, lineHeight = 14, tabular = true, color = "text-faint" }),
                })
            )
        end
        table.insert(sections, small(I18n:T("overview.compact.at"), "text-base"))
        table.insert(sections, ui.row({ key = "ctx-compact", w = "full", gap = 4, wrap = true }, chips))
        table.insert(sections, ui.text(I18n:T("overview.compact.hint"), { size = 12, weight = "regular" :: FontWeight, lineHeight = 18, color = "text-weak", wrap = true }))
    end

    for _, row in list do
        table.insert(
            sections,
            ui.row({ key = `ctx-row-{row.id}`, w = "full", gap = 10, align = "center" }, {
                ui.box({ w = 10, h = 10, radius = 2, fill = COLORS[row.id] }),
                ui.text(I18n:T(`overview.category.{row.id}`), { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, color = "text-base", truncate = true, grow = 1, minW = 0 }),
                small(tokens(row.tokens)),
                ui.box({ w = 56 }, { ui.text(percent(row.tokens, total), { size = 13, weight = "regular" :: FontWeight, lineHeight = 19.5, tabular = true, color = "text-strong", align = "end" }) }),
            })
        )
    end

    return ui.col({ key = "context-overview", w = "full", gap = 24 }, {
        environment,
        ui.col({ key = "context-window", w = "full", gap = 10 }, { heading(I18n:T("overview.context")), table.unpack(sections) }),
        modified,
    })
end

return overview
