// What the Updater plugin draws: Preferences > Updates (`section.tsx`) and What's New, with the
// notes of Cengokill's fork's GitHub releases.

const ui = require("@opencode/ui");

const view = {};

// Preferences > Updates: Release notes, desktop automatic checks (opencode#68277), desktop
// opt-in Install updates on quit (opencode#66501), and Check for updates.
view.section = function (i18n, v, input) {
    const rows = [
        ui.settingsRow(
            {
                id: "settings-release-notes",
                title: i18n.T("releaseNotes.title"),
                description: i18n.T("releaseNotes.description"),
            },
            ui.switch({
                key: "release-notes-switch",
                label: i18n.T("releaseNotes.title"),
                checked: input.releaseNotes,
                onChange: (event) => {
                    input.toggle(event.checked === true);
                },
            })
        ),
    ];
    if (input.showAutoCheck) {
        rows.push(
            ui.settingsRow(
                {
                    id: "settings-auto-check",
                    title: i18n.T("autoCheck.title"),
                    description: i18n.T("autoCheck.description"),
                },
                ui.switch({
                    key: "auto-check-switch",
                    label: i18n.T("autoCheck.title"),
                    disabled: input.autoCheckDisabled,
                    checked: input.autoCheckDisabled ? false : input.autoCheck,
                    onChange: (event) => {
                        input.toggleAutoCheck(event.checked === true);
                    },
                })
            )
        );
    }
    if (input.showInstallOnQuit) {
        rows.push(
            ui.settingsRow(
                {
                    id: "settings-install-on-quit",
                    title: i18n.T("installOnQuit.title"),
                    description: i18n.T("installOnQuit.description"),
                },
                ui.switch({
                    key: "install-on-quit-switch",
                    label: i18n.T("installOnQuit.title"),
                    disabled: input.installOnQuitDisabled,
                    checked: input.installOnQuitDisabled ? false : input.installOnQuit,
                    onChange: (event) => {
                        input.toggleInstallOnQuit(event.checked === true);
                    },
                })
            )
        );
    }
    // While a check or download runs: the button's loader beside the version and bytes copy.
    const button = ui.button({
        key: "check-updates-button",
        text: i18n.T(input.label),
        disabled: !input.enabled,
        loading: input.busy === true,
        onPress: input.run,
    });
    rows.push(
        ui.settingsRow(
            {
                id: "settings-check-updates",
                title: i18n.T("check.title"),
                description: input.progressLine || i18n.T(input.description || "check.description"),
            },
            button
        )
    );
    rows.push(
        ui.settingsRow(
            {
                id: "settings-whats-new",
                title: i18n.T("whatsNew.title"),
                description: i18n.T("whatsNew.description"),
            },
            ui.button({ key: "whats-new-button", text: i18n.T("whatsNew.open"), onPress: input.openNotes })
        )
    );
    return ui.settingsList({ key: "settings-updates", title: i18n.T("section.title") }, rows);
};

// What's New (Compositor Windows' window): the title, the app and its version, the notes in a
// liquid glass card that scrolls, Don't show these in the future, and Close. Several releases each
// start with their name. Cengokill's fork: Desktop's dialog pages through the changelog's
// highlights (`whats-new.tsx`), which the fork's releases don't carry.
view.notes = function (i18n, v, input) {
    const shown = input.shown;
    const body = [];
    if (shown.status === "ready") {
        const releases = shown.content.releases;
        releases.forEach((release, i) => {
            if (releases.length > 1) {
                body.push(
                    ui.text(release.title, {
                        key: `release-title-${i + 1}`,
                        size: 18,
                        weight: 600,
                        lineHeight: 26,
                        color: "text-strong",
                        wrap: true,
                        mt: i > 0 ? 24 : 0,
                    })
                );
            }
            body.push(
                ui.markdown({
                    key: `release-notes-${i + 1}`,
                    source: release.body,
                    size: 14,
                    lineHeight: 24,
                    selectable: true,
                    w: "full",
                })
            );
        });
    } else if (shown.status === "loading") {
        body.push(
            ui.row({ key: "release-loading", gap: 10, align: "center" }, [
                ui.loader({ size: 16 }),
                ui.text(i18n.T("whatsNew.loading"), { size: 14, color: "text-weak" }),
            ])
        );
    } else {
        body.push(
            ui.text(i18n.T("whatsNew.failed"), {
                key: "release-failed",
                size: 14,
                lineHeight: 22,
                color: "text-weak",
                wrap: true,
            })
        );
    }
    return ui.col({ key: "release-notes", w: "full", h: "full", pad: 32, gap: 20 }, [
        ui.col({ gap: 6 }, [
            ui.text(i18n.T("whatsNew.title"), {
                size: 30,
                weight: 650,
                lineHeight: 38,
                color: "text-strong",
                tracking: -0.4,
            }),
            ui.text(i18n.T("whatsNew.subtitle", { version: input.version }), {
                size: 14,
                lineHeight: 20,
                color: "text-weak",
            }),
        ]),
        ui.frame(
            {
                key: "release-card",
                glass: true,
                grow: 1,
                minH: 0,
                radius: 18,
                border: "border-weak",
                scrollY: true,
            },
            [ui.col({ px: 28, py: 24, gap: 4, w: "full" }, body)]
        ),
        ui.row({ align: "center", gap: 12 }, [
            // Turns release notes off, as Desktop's What's New offers (`whats-new.tsx`); Last update still opens it.
            ui.button({
                key: "release-hide",
                text: i18n.T("releaseNotes.action.hideFuture"),
                variant: "ghost",
                size: "small",
                onPress: input.disable,
            }),
            ui.spacer(),
            ui.button({
                key: "release-close",
                text: i18n.T("whatsNew.close"),
                variant: "primary",
                size: "large",
                autofocus: true,
                onPress: input.close,
            }),
        ]),
    ]);
};

module.exports = view;
