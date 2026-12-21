// What's New after an update: the fork's built-in release notes, read and filtered (plugins/updater/whatsnew.js).
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const whatsnew = require("../../plugins/updater/whatsnew.js");

const release = (tag, body, extra = {}) => ({ tag_name: tag, name: `Release ${tag}`, body, ...extra });

test("lecture et comparaison des versions", () => {
    assert.deepEqual(whatsnew.parse("v2026.12.5-2"), [2026, 12, 5, 2]);
    assert.deepEqual(whatsnew.parse(" 2026.12.5 "), [2026, 12, 5]);
    assert.equal(whatsnew.parse("latest"), null);
    assert.equal(whatsnew.parse(""), null);
    assert.equal(whatsnew.compare([2026, 12, 5], [2026, 12, 5, 0]), 0);
    assert.equal(whatsnew.compare([2026, 12, 6], [2026, 12, 5]), 1);
    assert.equal(whatsnew.compare([2026, 11], [2026, 12, 1]), -1);
});

test("le bloc de la langue de l'interface", () => {
    const body = "intro\n<!-- lang:fr -->\nBonjour\n<!-- lang:en -->\nHello\n";
    assert.equal(whatsnew.localized(body, "fr-FR").trim(), "Bonjour");
    assert.equal(whatsnew.localized(body, "de").trim(), "Hello");
    assert.equal(whatsnew.localized("<!-- lang:es -->Hola", "fr").trim(), "Hola");
    assert.equal(whatsnew.localized("sans blocs", "fr"), "sans blocs");
});

test("les images et commentaires sont retirés", () => {
    const body = "Titre\r\n\r\n<img src=x>\r\n\r\n![capture](a.png)\n\n\n<!-- note -->Fin";
    assert.equal(whatsnew.clean(body), "Titre\n\nFin");
});

test("les releases depuis la version vue la dernière fois, de la plus récente à la plus ancienne", () => {
    const json = [
        release("v2026.12.4", "quatre"),
        release("v2026.12.7", "sept"),
        release("v2026.12.6", "six"),
        release("v2026.12.5", "cinq"),
        release("v2026.12.8", "brouillon", { draft: true }),
        release("v2026.12.9", "préversion", { prerelease: true }),
        release("v2026.12.3", ""),
    ];
    const out = whatsnew.releases(json, "2026.12.7", "2026.12.4", "fr", false);
    assert.deepEqual(out.map((r) => r.version), ["2026.12.7", "2026.12.6", "2026.12.5"]);
    assert.equal(out[0].title, "Release v2026.12.7");
    assert.equal(out[0].body, "sept");
});

test("premier lancement : les notes de cette version seule, au plus MAX_RELEASES", () => {
    const json = Array.from({ length: 9 }, (_, i) => release(`v2026.12.${i + 1}`, `n${i + 1}`));
    assert.deepEqual(whatsnew.releases(json, "2026.12.3", null, "fr", false).map((r) => r.version), ["2026.12.3"]);
    assert.equal(whatsnew.releases(json, "2026.12.9", "2026.12.1", "fr", false).length, whatsnew.MAX_RELEASES);
});

test("un build local montre la release la plus récente quand on la demande", () => {
    const json = [release("v2026.12.5", "cinq"), release("v2026.12.6", "six")];
    assert.deepEqual(whatsnew.releases(json, "0.0.0-local", null, "fr", false), []);
    assert.deepEqual(whatsnew.releases(json, "0.0.0-local", null, "fr", true).map((r) => r.version), ["2026.12.6"]);
    assert.deepEqual(whatsnew.releases(null, "2026.12.5", null, "fr", true), []);
});

test("les notes sont dans l'application, en français et en anglais, la plus récente d'abord", () => {
    const notes = require("../../plugins/updater/notes.js");
    assert.ok(notes.length > 0);
    for (const item of notes) {
        assert.ok(whatsnew.parse(item.tag_name), item.tag_name);
        assert.match(item.body, /<!--\s*lang:fr\s*-->/);
        assert.match(item.body, /<!--\s*lang:en\s*-->/);
    }
    const versions = notes.map((item) => whatsnew.parse(item.tag_name));
    for (let i = 1; i < versions.length; i++) {
        assert.equal(whatsnew.compare(versions[i - 1], versions[i]), 1);
    }
});

test("au démarrage : rien pour une version inchangée, pas de notes pour un build local", () => {
    const notes = () => [release("v2", "deux")];
    const input = { version: "2", previousVersion: "1", published: true, enabled: true, locale: "fr" };
    assert.deepEqual(whatsnew.startup({ ...input, previousVersion: "2" }, notes), []);
    assert.deepEqual(whatsnew.startup({ ...input, published: false }, notes), [{ type: "mark-seen", version: "2" }]);
    assert.deepEqual(whatsnew.startup({ ...input, enabled: false }, notes), [{ type: "mark-seen", version: "2" }]);
    assert.deepEqual(whatsnew.startup(input, notes).map((e) => e.type), ["mark-seen", "open"]);
    assert.deepEqual(whatsnew.startup({ ...input, version: "3", previousVersion: "2" }, notes), [{ type: "mark-seen", version: "3" }]);
});

test("la fenêtre montre les notes, ou dit qu'il n'y en a pas", () => {
    let [state, effects] = whatsnew.show(whatsnew.CLOSED, { type: "requested", content: { releases: [{}] } });
    assert.equal(state.status, "ready");
    assert.ok(effects.some((e) => e.type === "open-dialog"));
    [state] = whatsnew.show(state, { type: "closed" });
    assert.equal(state.status, "closed");
    [state] = whatsnew.show(state, { type: "requested", content: { releases: [] } });
    assert.equal(state.status, "failed");
});

test("le générateur remplace la release de même tag et la met en tête", async () => {
    const { withRelease, render } = await import("../../scripts/release-notes.mjs");
    const out = withRelease([{ tag_name: "v2" }, { tag_name: "v1" }], { tag_name: "v1", n: 1 });
    assert.deepEqual(out.map((r) => r.tag_name), ["v1", "v2"]);
    assert.match(render([{ tag_name: "v1", name: "Un", body: "a\r\n<img src=x>b" }]), /"a",\s+"b"/);
});
