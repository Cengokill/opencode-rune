#!/usr/bin/env node
// A fake chat model for trying the app without loading a real one: an OpenAI-compatible server
// (`/v1/models`, `/v1/chat/completions`, streamed or not) that always answers from a fixed list
// ("OK", "Je ne sais pas", short phrases) after a short pause.
//
// It is a development aid, not a test: nothing asserts on its answers. Keywords in the last user
// message pick a special reply, so each part of the interface can be looked at:
//
//   lent / slow     a long reply streamed slowly (~40 tokens/s): the live speed beside Working
//   raisonne / think  some reasoning first, then the answer: the Thinking disclosure
//   long            a long reply with headings, a list, a code block and a wide table
//   tableau / table  a wide table alone: the conversation-width control and "wide tables"
//   erreur / error  an HTTP 500: how a failed turn looks
//   (anything else) a random pick from the list below
//
// Usage: node scripts/fake-model/server.mjs [--port 11499] [--mode mixed|ok|unknown]
// `launch.ps1` starts it together with the app and points the app at it.

import http from "node:http";

const args = process.argv.slice(2);
const flag = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback;
};
const PORT = Number(flag("port", process.env.FAKE_MODEL_PORT || "11499"));
const MODE = flag("mode", process.env.FAKE_MODEL_MODE || "mixed");
const MODEL = "fake-agent";

const PHRASES = [
  "OK",
  "OK",
  "Je ne sais pas.",
  "Je ne sais pas, mais je peux chercher si vous voulez.",
  "C'est noté.",
  "Bien reçu, je m'en occupe.",
  "Les bananes ne volent pas, mais les idées parfois.",
  "Il faudrait demander à la machine à café.",
  "Réponse préparée à l'avance, aucun modèle n'a été chargé.",
  "Peut-être. Ou peut-être pas.",
  "Trente-sept, évidemment.",
];

const WORDS = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore magna aliqua".split(" ");

const pick = (list) => list[Math.floor(Math.random() * list.length)];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function sentence(n) {
  return Array.from({ length: n }, () => pick(WORDS)).join(" ") + ".";
}

function longReply() {
  const rows = ["| Colonne | Valeur | Détail | Remarque | Autre colonne | Encore une | Et une dernière |", "| --- | --- | --- | --- | --- | --- | --- |"];
  for (let i = 1; i <= 5; i++) {
    rows.push(`| ligne ${i} | ${i * 17} | ${sentence(3)} | ${sentence(2)} | ${sentence(4)} | ${sentence(3)} | ${sentence(2)} |`);
  }
  return [
    "# Réponse longue de démonstration",
    "",
    sentence(24),
    "",
    "## Liste",
    "",
    "- premier point : " + sentence(6),
    "- deuxième point : " + sentence(8),
    "- troisième point : " + sentence(5),
    "",
    "## Code",
    "",
    "```rust",
    "fn main() {",
    '    println!("Bonjour depuis le faux modèle");',
    "}",
    "```",
    "",
    "## Tableau",
    "",
    ...rows,
    "",
    sentence(30),
  ].join("\n");
}

function tableReply() {
  const head = ["| Nom | Description | Exemple | Valeur par défaut | Obligatoire | Remarque | Autre | Encore |", "| --- | --- | --- | --- | --- | --- | --- | --- |"];
  const rows = Array.from({ length: 6 }, (_, i) => `| option-${i + 1} | ${sentence(4)} | ${sentence(2)} | ${i * 3} | ${i % 2 ? "oui" : "non"} | ${sentence(3)} | ${sentence(2)} | ${sentence(2)} |`);
  return ["Voici un tableau large :", "", ...head, ...rows].join("\n");
}

function lastUserText(body) {
  const messages = Array.isArray(body.messages) ? body.messages : [];
  for (let i = messages.length - 1; i >= 0; i--) {
    const m = messages[i];
    if (m && m.role === "user") {
      if (typeof m.content === "string") return m.content;
      if (Array.isArray(m.content)) return m.content.map((p) => (typeof p === "string" ? p : p.text || "")).join(" ");
    }
  }
  return "";
}

function isTitleRequest(body) {
  const system = (body.messages || []).filter((m) => m.role === "system").map((m) => (typeof m.content === "string" ? m.content : "")).join(" ");
  // The agent's own prompt is long and comes with tools; the title helper's is short and has none.
  if (Array.isArray(body.tools) && body.tools.length) return false;
  return system.length < 4000 && /\btitle\b/i.test(system);
}

// What to say: `reasoning` first (optional), `text`, and how fast to stream it.
function plan(body) {
  if (isTitleRequest(body)) return { text: "Conversation de démonstration", tps: 0 };
  const asked = lastUserText(body).toLowerCase();
  if (/\b(erreur|error)\b/.test(asked)) return { fail: true };
  if (/\b(lent|slow)\b/.test(asked)) {
    return { text: Array.from({ length: 12 }, () => sentence(16)).join(" "), tps: 40 };
  }
  if (/\b(raisonne|think)\b/.test(asked)) {
    return { reasoning: "Je regarde la question. " + sentence(18) + " Je conclus. ", text: pick(PHRASES), tps: 30 };
  }
  if (/\b(tableau|table)\b/.test(asked)) return { text: tableReply(), tps: 120 };
  if (/\blong\b/.test(asked)) return { text: longReply(), tps: 120 };
  if (MODE === "ok") return { text: "OK", tps: 0 };
  if (MODE === "unknown") return { text: "Je ne sais pas.", tps: 0 };
  return { text: pick(PHRASES), tps: 0 };
}

const tokens = (s) => s.match(/\S+\s*/g) || [];
const usage = (prompt, completion) => ({ prompt_tokens: prompt, completion_tokens: completion, total_tokens: prompt + completion });
const roughPrompt = (body) => Math.max(1, Math.round(JSON.stringify(body.messages || []).length / 4));

function chunk(id, delta, finish = null, extra = {}) {
  return `data: ${JSON.stringify({ id, object: "chat.completion.chunk", created: Math.floor(Date.now() / 1000), model: MODEL, choices: [{ index: 0, delta, finish_reason: finish }], ...extra })}\n\n`;
}

async function stream(res, body, p) {
  const id = "chatcmpl-fake-" + Date.now();
  res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache", connection: "keep-alive" });
  res.write(chunk(id, { role: "assistant", content: "" }));
  // A pause so the Working state is seen before the first word.
  await sleep(400);
  const pause = p.tps > 0 ? 1000 / p.tps : 0;
  let produced = 0;
  if (p.reasoning) {
    for (const t of tokens(p.reasoning)) {
      res.write(chunk(id, { reasoning_content: t }));
      produced++;
      await sleep(pause || 20);
    }
  }
  for (const t of tokens(p.text)) {
    res.write(chunk(id, { content: t }));
    produced++;
    await sleep(pause || 15);
  }
  res.write(chunk(id, {}, "stop"));
  if (body.stream_options && body.stream_options.include_usage) {
    res.write(`data: ${JSON.stringify({ id, object: "chat.completion.chunk", created: Math.floor(Date.now() / 1000), model: MODEL, choices: [], usage: usage(roughPrompt(body), produced) })}\n\n`);
  }
  res.write("data: [DONE]\n\n");
  res.end();
}

function json(res, status, value) {
  res.writeHead(status, { "content-type": "application/json" });
  res.end(JSON.stringify(value));
}

const server = http.createServer((req, res) => {
  if (req.method === "GET" && /^\/v1\/models\/?$/.test(req.url)) {
    return json(res, 200, { object: "list", data: [{ id: MODEL, object: "model", created: 0, owned_by: "fake" }] });
  }
  if (req.method === "POST" && /^\/v1\/chat\/completions\/?$/.test(req.url)) {
    let raw = "";
    req.on("data", (d) => (raw += d));
    req.on("end", async () => {
      let body = {};
      try {
        body = JSON.parse(raw || "{}");
      } catch {
        return json(res, 400, { error: { message: "invalid JSON" } });
      }
      const p = plan(body);
      console.log(`[fake-model] ${new Date().toLocaleTimeString()} ${p.fail ? "error 500" : `reply ${(p.text || "").length} chars`} <- ${lastUserText(body).slice(0, 60).replace(/\s+/g, " ")}`);
      if (p.fail) return json(res, 500, { error: { message: "Erreur simulée par le faux modèle", type: "server_error" } });
      if (body.stream) return stream(res, body, p);
      await sleep(300);
      const text = (p.reasoning ? "" : "") + p.text;
      return json(res, 200, {
        id: "chatcmpl-fake-" + Date.now(),
        object: "chat.completion",
        created: Math.floor(Date.now() / 1000),
        model: MODEL,
        choices: [{ index: 0, message: { role: "assistant", content: text, ...(p.reasoning ? { reasoning_content: p.reasoning } : {}) }, finish_reason: "stop" }],
        usage: usage(roughPrompt(body), tokens(text).length),
      });
    });
    return;
  }
  json(res, 404, { error: { message: `no route ${req.method} ${req.url}` } });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`[fake-model] http://127.0.0.1:${PORT}/v1 (model "${MODEL}", mode ${MODE})`);
});
