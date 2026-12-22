// `SessionContextUsage` (indicator.tsx): the narrow header's usage popover menu and the ring
// that leads the Context tab's title. The session header button itself is rendered natively by
// the desktop shell and wakes this plugin on click.

const ui = require("@opencode/ui");

const indicator = {};

function usageStats(env, s, unmeasured) {
    const u = s.usage;
    const total = u ? u.input + u.output + u.reasoning + u.cacheRead + u.cacheWrite : unmeasured ? null : 0;
    let percent = null;
    let modelInfo = null;
    if (u && s.usageProviderId && s.usageModelId) {
        modelInfo = env.Models.Get(s.usageProviderId, s.usageModelId);
        const limit = modelInfo.contextLimit;
        if (limit != null && limit > 0) {
            percent = Math.round((total / limit) * 100);
        }
    }
    return { total, percent, modelInfo };
}

indicator.usage = function (env, s, unmeasured) {
    const stats = usageStats(env, s, unmeasured);
    // Spend anywhere in the family shows the cost, even on a free model; an unknown model too,
    // except OpenCode Go at zero spend (`indicator.tsx`).
    let provider = s.providerId;
    let model = s.modelId;
    if (model == null || model === "") {
        provider = s.usageProviderId;
        model = s.usageModelId;
    }
    let showCost = s.cost > 0;
    if (!showCost) {
        if (provider === "opencode-go") {
            showCost = false;
        } else if (model == null || model === "") {
            showCost = true;
        } else {
            const resolvedProvider = provider || "";
            const info =
                stats.modelInfo !== null && resolvedProvider === s.usageProviderId && model === s.usageModelId
                    ? stats.modelInfo
                    : env.Models.Get(resolvedProvider, model);
            showCost = info.modelName == null || info.paid === true;
        }
    }
    return { total: stats.total, percent: stats.percent, cost: s.cost, showCost };
};

// The Context tab label's ring at `percent`: Desktop's ProgressCircle in its indicator look.
function ring(percent) {
    return ui.progressCircle({
        appearance: "indicator",
        size: 16,
        strokeWidth: 2,
        percentage: percent,
        overlay: "surface-press",
    });
}

function themeKey(env) {
    const theme = env.Theme.Current();
    return `${theme.id}:${theme.scheme}`;
}

// Cengokill's fork: the narrow header's usage menu is the context window's detail (`usage_menu.js`),
// with the compaction threshold, rather than official's four lines.
let _usageMenu = null;
indicator.menu = function (env, view, props) {
    return (_usageMenu || (_usageMenu = require("./usage_menu"))).menu(env, view, props);
};

// The Context tab's label: the ring in its indicator look, 8 from the title, which keeps the
// trigger's muted ink (`packages/gui-plugins/src/context/renderer.tsx:22-26`; `truncate` +
// `minW = 0` so the title shortens with an ellipsis in a narrow tab rather than overlapping
// the close button).
indicator.label = function (env, view, props) {
    const session = props.sessionId ? env.Sessions.Get(props.sessionId) : null;
    const percent = session ? (usageStats(env, session, false).percent ?? 0) : 0;
    const localeId = env.I18n.Locale().id;
    return view.Memo("tab-label", `${percent}:${themeKey(env)}:${localeId}`, () => {
        return ui.row({ shrink: true, minW: 0, gap: 8, align: "center" }, [
            ring(percent),
            ui.text(env.I18n.T("tab.title"), {
                size: 13,
                weight: "regular",
                lineHeight: 16,
                tracking: -0.04,
                tabular: true,
                color: "text-muted",
                truncate: true,
                shrink: true,
                minW: 0,
            }),
        ]);
    });
};

module.exports = indicator;
