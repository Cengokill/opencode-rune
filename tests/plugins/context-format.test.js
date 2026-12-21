// How the Context panel writes counts, sizes and shares (plugins/context/analyze.js).
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const analyze = require("../../plugins/context/analyze.js");

test("nombres de tokens", () => {
    assert.equal(analyze.fmtTok(0), "0");
    assert.equal(analyze.fmtTok(999), "999");
    assert.equal(analyze.fmtTok(1234), "1.2k");
    assert.equal(analyze.fmtTok(45678), "46k");
    assert.equal(analyze.fmtTok(1000000), "1M");
    assert.equal(analyze.fmtTok(1250000), "1.25M");
    assert.equal(analyze.fmtTok(12500000), "13M");
    assert.equal(analyze.fmtTok(-2000), "-2.0k");
    assert.equal(analyze.fmtTok(undefined), "0");
});

test("tailles", () => {
    assert.equal(analyze.fmtBytes(512), "512 B");
    assert.equal(analyze.fmtBytes(2048), "2 KB");
    assert.equal(analyze.fmtBytes(3 * 1024 * 1024), "3.0 MB");
});

test("parts du contexte", () => {
    assert.equal(analyze.fmtPct(0), "0%");
    assert.equal(analyze.fmtPct(0.0005), "<0.1%");
    assert.equal(analyze.fmtPct(0.005), "0.5%");
    assert.equal(analyze.fmtPct(0.4567), "46%");
});

test("libellés des catégories, traduits", () => {
    const env = { I18n: { T: (key, args) => (args && args.count != null ? `${key}:${args.count}` : key) } };
    assert.equal(analyze.bucketLabel(env, { id: "agents_global", count: 3 }), "category.agentsGlobalCount:3");
    assert.equal(analyze.bucketLabel(env, { id: "agents_local", count: 1 }), "category.agentsLocal");
    assert.equal(analyze.bucketLabel(env, null, "repli"), "repli");
});
