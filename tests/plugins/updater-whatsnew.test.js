// What's New after an update: the fork's GitHub releases, read and filtered (plugins/updater/whatsnew.js).
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const whatsnew = require("../../plugins/updater/whatsnew.js");

const release = (tag, body, extra = {}) => ({ tag_name: tag, name: `Release ${tag}`, body, ...extra });

test("les notes viennent des releases du fork", () => {
    assert.match(whatsnew.RELEASES_URL, /^https:\/\/api\.github\.com\/repos\/Cengokill\/opencode-rune\/releases/);
    assert.doesNotMatch(whatsnew.RELEASES_URL, /opencode\.ai/);
});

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

test("au démarrage : rien pour une version inchangée ou un build local", () => {
    assert.deepEqual(whatsnew.init({ version: "1", previousVersion: "1", published: true, enabled: true }), [{ status: "done" }, []]);
    assert.deepEqual(whatsnew.init({ version: "2", previousVersion: "1", published: false, enabled: true })[1], [{ type: "mark-seen", version: "2" }]);
    const [state, effects] = whatsnew.init({ version: "2", previousVersion: "1", published: true, enabled: true });
    assert.equal(state.status, "loading");
    assert.equal(effects[0].type, "load");
});

test("une release chargée s'ouvre une fois, un échec la laisse non vue", () => {
    const loading = { status: "loading", version: "2" };
    const content = { releases: [{ version: "2" }] };
    const [, opened] = whatsnew.transition(loading, { type: "loaded", content });
    assert.deepEqual(opened.map((e) => e.type), ["abort-load", "mark-seen", "open"]);
    const [, failed] = whatsnew.transition(loading, { type: "load.failed" });
    assert.deepEqual(failed, [{ type: "abort-load" }]);
    assert.deepEqual(whatsnew.transition({ status: "done" }, { type: "loaded", content }), [{ status: "done" }, []]);
});

test("la fenêtre ouverte depuis le menu : une seule requête à la fois", () => {
    let [state, effects] = whatsnew.show(whatsnew.CLOSED, { type: "requested" });
    assert.equal(state.status, "loading");
    assert.ok(effects.some((e) => e.type === "fetch-notes"));
    [state, effects] = whatsnew.show(state, { type: "requested" });
    assert.deepEqual(effects, [{ type: "open-dialog" }]);
    [state] = whatsnew.show(state, { type: "notes.loaded", content: { releases: [{}] } });
    assert.equal(state.status, "ready");
    [state] = whatsnew.show({ status: "loading" }, { type: "notes.loaded", content: { releases: [] } });
    assert.equal(state.status, "failed");
});
