// The context usage menu (plugins/context/usage_menu.js) leads to the Context side panel.
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const Module = require("node:module");

// The host's modules don't exist under node: elements become plain objects.
const element = (type) => (props, children) => ({ type, props, children });
const stubs = {
    "@opencode/ui": { col: element("col"), row: element("row"), box: element("box"), text: element("text"), icon: element("icon") },
    "./palette": { resolve: () => ({}) },
    "./analyze": {
        load: () => ({
            source: "ready",
            reconcile: { kind: "ok" },
            baseEstTok: 100,
            measured: 100,
            limit: 1000,
            usagePct: 10,
            buckets: [],
            unattributedTok: 0,
        }),
    },
};
const load = Module._load;
Module._load = function (request, ...rest) {
    return Object.hasOwn(stubs, request) ? stubs[request] : load.call(this, request, ...rest);
};
const { menu } = require("../../plugins/context/usage_menu.js");
Module._load = load;

function find(node, key) {
    if (!node) return null;
    if (node.props && node.props.key === key) return node;
    for (const child of Array.isArray(node.children) ? node.children : []) {
        const hit = find(child, key);
        if (hit) return hit;
    }
    return null;
}

test("le bouton de la fenêtre ouvre le panneau du contexte", () => {
    const calls = [];
    const env = {
        Sessions: { Routed: () => ({ id: "session" }) },
        I18n: { T: (key) => key, Number: (value) => String(value) },
        Theme: {},
        Popover: { Close: () => calls.push("close") },
        Layout: { OpenPanel: (id) => calls.push(`open:${id}`) },
    };
    const button = find(menu(env, { Handler: (fn) => fn }), "context-usage-view");
    assert.ok(button, "bouton absent");
    button.props.onPress();
    assert.deepEqual(calls, ["close", "open:main"]);
});
