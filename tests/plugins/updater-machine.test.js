// The window's update action (plugins/updater/machine.js): one check or install at a time.
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const machine = require("../../plugins/updater/machine.js");

test("une vérification démarre puis se termine", () => {
    let [state, effects] = machine.transition(machine.initial, { type: "action.requested", action: "check", available: true });
    assert.deepEqual(state, { status: "checking", attempt: 1 });
    assert.deepEqual(effects, [{ type: "run", action: "check", attempt: 1 }]);
    [state, effects] = machine.transition(state, { type: "action.done", attempt: 1 });
    assert.deepEqual(state, { status: "idle", issued: 1 });
});

test("une seconde vérification rejoint la première", () => {
    const checking = { status: "checking", attempt: 1 };
    assert.deepEqual(machine.transition(checking, { type: "action.requested", action: "check", available: true }), [checking, []]);
});

test("une installation prend la main sur une vérification", () => {
    const [state, effects] = machine.transition({ status: "checking", attempt: 1 }, { type: "action.requested", action: "install", available: true });
    assert.deepEqual(state, { status: "installing", attempt: 2 });
    assert.equal(effects[0].action, "install");
    assert.deepEqual(machine.transition(state, { type: "action.done", attempt: 1 })[0], state);
});

test("sans mise à jour possible : un seul message d'échec", () => {
    assert.deepEqual(machine.transition(machine.initial, { type: "action.requested", action: "check", available: false })[1], [{ type: "toast-failed" }]);
});

test("après la fermeture, plus rien ne bouge", () => {
    const [state] = machine.transition(machine.initial, { type: "disposed" });
    assert.deepEqual(machine.transition(state, { type: "action.requested", action: "check", available: true }), [state, []]);
});
