--!strict
-- What the Updater plugin draws: Preferences > Updates (`section.tsx`) and What's New.

local ui = require("@opencode/ui")
local whatsnew = require("./whatsnew")

local view = {}

-- Preferences > Updates: Release notes, desktop opt-in Install updates on quit (opencode#66501),
-- and Check for updates with the one action the state offers.
function view.section(
    i18n: I18n,
    v: View,
    input: {
        releaseNotes: boolean,
        showInstallOnQuit: boolean,
        installOnQuit: boolean,
        installOnQuitDisabled: boolean,
        label: string,
        description: string?,
        enabled: boolean,
        toggle: (on: boolean) -> (),
        toggleInstallOnQuit: (on: boolean) -> (),
        run: () -> (),
        openNotes: () -> (),
    }
): UiNode
    local rows: { UiNode } = {
        ui.settingsRow(
            { id = "settings-release-notes", title = i18n:T("releaseNotes.title"), description = i18n:T("releaseNotes.description") },
            ui.switch({
                key = "release-notes-switch",
                label = i18n:T("releaseNotes.title"),
                checked = input.releaseNotes,
                onChange = v:Handler(function(event)
                    input.toggle((event :: any).checked == true)
                end),
            })
        ),
    }
    if input.showInstallOnQuit then
        table.insert(
            rows,
            ui.settingsRow(
                { id = "settings-install-on-quit", title = i18n:T("installOnQuit.title"), description = i18n:T("installOnQuit.description") },
                ui.switch({
                    key = "install-on-quit-switch",
                    label = i18n:T("installOnQuit.title"),
                    disabled = input.installOnQuitDisabled,
                    checked = if input.installOnQuitDisabled then false else input.installOnQuit,
                    onChange = v:Handler(function(event)
                        input.toggleInstallOnQuit((event :: any).checked == true)
                    end),
                })
            )
        )
    end
    table.insert(
        rows,
        ui.settingsRow(
            { id = "settings-check-updates", title = i18n:T("check.title"), description = i18n:T(input.description or "check.description") },
            ui.button({
                key = "check-updates-button",
                text = i18n:T(input.label),
                disabled = not input.enabled,
                onPress = v:Handler(input.run),
            })
        )
    )
    table.insert(
        rows,
        ui.settingsRow(
            { id = "settings-whats-new", title = i18n:T("whatsNew.title"), description = i18n:T("whatsNew.description") },
            ui.button({ key = "whats-new-button", text = i18n:T("whatsNew.open"), onPress = v:Handler(input.openNotes) })
        )
    )
    return ui.settingsList({ key = "settings-updates", title = i18n:T("section.title") }, rows)
end

-- What's New (Compositor Windows' window): the title, the app and its version, the notes in a
-- liquid glass card that scrolls, Don't show these in the future, and Continue. Several releases each start with their name.
function view.notes(i18n: I18n, v: View, input: { shown: whatsnew.Shown, version: string, close: () -> (), disable: () -> () }): UiNode
    local shown = input.shown
    local body: { UiNode } = {}
    if shown.status == "ready" then
        local releases = shown.content.releases
        for i, release in releases do
            if #releases > 1 then
                table.insert(body, ui.text(release.title, { key = `release-title-{i}`, size = 18, weight = 600, lineHeight = 26, color = "text-strong", wrap = true, mt = if i > 1 then 24 else 0 }))
            end
            table.insert(body, ui.markdown({ key = `release-notes-{i}`, source = release.body, size = 14, lineHeight = 24, selectable = true, w = "full" }))
        end
    elseif shown.status == "loading" then
        table.insert(body, ui.row({ key = "release-loading", gap = 10, align = "center" }, {
            ui.loader({ size = 16 }),
            ui.text(i18n:T("whatsNew.loading"), { size = 14, color = "text-weak" }),
        }))
    else
        table.insert(body, ui.text(i18n:T("whatsNew.failed"), { key = "release-failed", size = 14, lineHeight = 22, color = "text-weak", wrap = true }))
    end
    return ui.col({ key = "release-notes", w = "full", h = "full", pad = 32, gap = 20 }, {
        ui.col({ gap = 6 }, {
            ui.text(i18n:T("whatsNew.title"), { size = 30, weight = 650, lineHeight = 38, color = "text-strong", tracking = -0.4 }),
            ui.text(i18n:T("whatsNew.subtitle", { version = input.version }), { size = 14, lineHeight = 20, color = "text-weak" }),
        }),
        ui.frame({ key = "release-card", glass = true, grow = 1, minH = 0, radius = 18, border = "border-weak", scrollY = true }, {
            ui.col({ px = 28, py = 24, gap = 4, w = "full" }, body),
        }),
        ui.row({ align = "center", gap = 12 }, {
            -- Turns release notes off, as Desktop's What's New offers (`whats-new.tsx`); Last update still opens it.
            ui.button({ key = "release-hide", text = i18n:T("releaseNotes.action.hideFuture"), variant = "ghost", size = "small", onPress = v:Handler(input.disable) }),
            ui.spacer(),
            ui.button({ key = "release-continue", text = i18n:T("whatsNew.continue"), variant = "primary", size = "large", autofocus = true, onPress = v:Handler(input.close) }),
        }),
    })
end

return view
