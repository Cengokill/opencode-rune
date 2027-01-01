<p align="left"><img src="docs/assets/readme/icon.png" width="108" alt="OpenCode (Rune) icon"></p>

# OpenCode (Rune)

I use OpenCode every day, and I wanted a desktop app that starts instantly, stays light and does the small things I kept missing. OpenCode (Rune) is OpenCode Desktop rewritten from scratch in Rust on [Rune](https://github.com/anomalyco/rune), with no Electron and no DOM.

This repository is a fork of [anomalyco/opencode-rune](https://github.com/anomalyco/opencode-rune). It follows the official `dev` branch and adds its own features on top: a new look, conversation export and import, achievements, context tools, an offline package and a French interface.

It is open source, so take what is useful to you.

![A session with vertical tabs grouped by project, a code block, the response time, the width slider and the context gauge](docs/assets/readme/session-light.png)

## Installation

### Download

Get the Windows x64 setup or ZIP from the [latest release](https://github.com/Cengokill/opencode-rune/releases/latest). The builds are not signed, and a release can be older than the `develop` branch: build from source to get everything listed here.

### Without network

On a Windows x64 PC with no network, clone or copy this repository and run the app and its OpenCode server straight from `offline/`, without Rust or Node.js:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\offline.ps1
```

## Features

### Sessions and conversations
- Export conversations to one JSON file per session, and import them back with a review of what is new, unchanged or continued
- Long press a message, yours or the agent's, to lift it and drop it on the folder to fork the conversation
- Tab groups by project with coloured pills, vertical or horizontal tabs, snoozing and archiving
- Last message date on each row of the home screen
- "My skills" button that opens the OpenCode skills folder

![Home screen with projects, export and import buttons and sessions sorted by day](docs/assets/readme/home.png)

### Context and timing
- Context gauge in the header with tokens used and cost; click it for the Context panel, translated into French
- Automatic compaction and its buffer, set from the app with the official OpenCode server
- Optional status bar under the composer with project, branch, agent, model, effort and context
- Response time and total session time, and live throughput in tokens per second while the model writes

### Look and feel
- Compositor light and dark theme, capsule buttons with a halo that follows the pointer
- Liquid glass popovers, toasts and dialogs; iOS style switches
- Conversation width slider in the header, widening by itself for tables
- Long prompts fold from the top
- Seasonal activity indicators on a few dates of the year, which can be turned off

![Appearance settings with the light Compositor theme and liquid glass](docs/assets/readme/appearance.png)

![Sidebar showing the seasonal activity indicator on running sessions](docs/assets/readme/seasonal.png)

### Achievements
- 140 achievements in a progress tree, with ranks and points, counted on your computer only
- Animated, clickable notification when you unlock one, with a choice of sounds

![Achievement tree with the notification of a newly unlocked achievement](docs/assets/readme/achievements.png)

### From upstream
- GPU text rendering, Ghostty terminal tabs, code and split diffs, diagrams and generative UI
- Built-in browser pane fetched only when you open it, Office file previews, local voice dictation
- JavaScript plugins that reload live, and more than 60 languages

### Updates
- Release builds check this fork's GitHub releases and open the release page; nothing installs by itself
- "What's new" window with the release notes, in French or English

## Requirements

- Windows 10 or 11, x64, for the builds published here (the code also builds on macOS and Linux)
- Rust (the version in `rust-toolchain.toml`), plus Node.js or Bun, to build from source

## Translations

The interface is complete in French and English. Other languages come from upstream, so the features added by this fork may show in English.

## Building

Run the app with fast rebuilds and plugin hot reload; the pinned OpenCode server is downloaded once and placed next to it:

```powershell
pwsh scripts/dev-fast.ps1
```

On macOS or Linux, run `scripts/dev-fast.sh`. For a plain run, use `cargo run -p opencode-desktop -- --live`. To try the interface without a real model, see [`scripts/fake-model`](scripts/fake-model/README.md). Profiles and linkers are covered in [docs/fast-builds.md](docs/fast-builds.md).

The screenshots above are rendered offscreen by the app itself, from its built-in sample data. Named scenes such as `achievements-toast` need the `stories` feature, which `scripts/dev-fast.ps1` and `scripts/dev-fast.sh` leave out:

```powershell
cargo build --profile dev-fast -p opencode-desktop --features stories
target\dev-fast\opencode-desktop.exe --scene achievements-toast --size 1440x900 --scale 2 --theme light --language en --at 1.5 --snap achievements.png
```

## Contributing

Check a change by running the app, then run the tests and the guardrails (they also run on every pull request):

```powershell
cargo test --workspace
```

```powershell
node --test "tests/plugins/*.test.js"
```


```powershell
pwsh scripts/guardrails.ps1
```

See [AGENTS.md](AGENTS.md) for the working rules and [ARCHITECTURE.md](ARCHITECTURE.md) for the crates and where each thing lives.

## License

MIT — see [LICENSE](LICENSE). Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

OpenCode and Rune are the work of [Anomaly](https://anoma.ly). The layout of this page follows [Compositor](https://github.com/robbietilton/Compositor).
