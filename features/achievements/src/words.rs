//! Reading meaning into words: which commands are tests, which text says thanks, which file
//! extension is which language. All of it guesses, and a wrong guess only costs an achievement.

/// Programs that run tests whatever follows them.
const TEST_PROGRAMS: [&str; 12] =
    ["pytest", "vitest", "jest", "mocha", "ctest", "phpunit", "rspec", "playwright", "cypress", "ava", "tox", "nextest"];
/// Programs that run tests when one of [`TEST_WORDS`] follows.
const RUNNERS: [&str; 20] = [
    "cargo", "npm", "pnpm", "yarn", "bun", "deno", "go", "dotnet", "mvn", "mvnw", "gradle", "gradlew", "make", "just", "mix", "swift", "zig",
    "flutter", "dart", "bazel",
];
const TEST_WORDS: [&str; 4] = ["test", "tests", "check:test", "vstest"];

/// Whether `command` runs a test suite.
pub fn is_test_command(command: &str) -> bool {
    command.split(['\n', ';', '&', '|']).any(|part| {
        // `CI=1 npm test`: the variables come first.
        let mut words = part.split_whitespace().skip_while(|w| w.contains('=')).map(program);
        let Some(first) = words.next() else { return false };
        if TEST_PROGRAMS.contains(&first) {
            return true;
        }
        let mut rest = words.take(4);
        match first {
            "python" | "python3" | "py" | "npx" | "bunx" | "uv" | "poetry" | "bundle" => {
                rest.any(|w| TEST_PROGRAMS.contains(&w) || w == "unittest")
            }
            _ => RUNNERS.contains(&first) && rest.any(|w| TEST_WORDS.contains(&w) || w.starts_with("test:") || TEST_PROGRAMS.contains(&w)),
        }
    })
}

/// Whether every command a script reports (`"exitCode":0`) succeeded; `None` when it reports none.
pub fn exits(answer: &str) -> Option<bool> {
    let codes = answer.split("\"exitCode\":").skip(1).map(|rest| {
        let rest = rest.trim_start();
        rest.strip_prefix('0').is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_digit()))
    });
    codes.reduce(|all, ok| all && ok)
}

/// A command's program without its folder and Windows extension.
fn program(word: &str) -> &str {
    let name = word.trim_matches(['"', '\'']).rsplit(['/', '\\']).next().unwrap_or(word);
    [".exe", ".cmd", ".bat"].iter().find_map(|ext| name.strip_suffix(ext)).unwrap_or(name)
}

/// Whether `text` reports an HTTP 404: the number alone, on a line that speaks of an error.
pub fn mentions_not_found(text: &str) -> bool {
    text.lines().filter(|line| line.contains("404")).take(50).any(|line| {
        let alone = line.split(|c: char| !c.is_alphanumeric()).any(|w| w == "404");
        let line = line.to_ascii_lowercase();
        alone && ["not found", "http", "status", "error", "introuvable"].iter().any(|w| line.contains(w))
    })
}

/// Whether `text` thanks the agent.
pub fn thanks(text: &str) -> bool {
    const WORDS: [&str; 14] = [
        "merci", "thanks", "thank", "thx", "gracias", "danke", "grazie", "obrigado", "obrigada", "arigato", "dziękuję", "спасибо", "tack", "takk",
    ];
    ["ありがとう", "谢谢", "謝謝"].iter().any(|w| text.contains(w))
        || text.split(|c: char| !c.is_alphanumeric()).take(400).any(|w| WORDS.contains(&w.to_lowercase().as_str()))
}

/// The language of a file, by its extension; `None` for the unknown.
pub(crate) fn language(path: &str) -> Option<&'static str> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or(name, |(_, ext)| ext).to_ascii_lowercase();
    Some(match ext.as_str() {
        "rs" => "rust",
        "ts" | "tsx" | "mts" | "cts" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "py" | "pyi" => "python",
        "go" => "go",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "swift" => "swift",
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => "c++",
        "cs" => "c#",
        "fs" | "fsx" => "f#",
        "vb" => "visual basic",
        "rb" | "erb" => "ruby",
        "php" => "php",
        "lua" | "luau" => "lua",
        "sh" | "bash" | "zsh" | "fish" => "shell",
        "ps1" | "psm1" => "powershell",
        "bat" | "cmd" => "batch",
        "html" | "htm" => "html",
        "css" => "css",
        "scss" | "sass" | "less" => "sass",
        "vue" => "vue",
        "svelte" => "svelte",
        "astro" => "astro",
        "sql" => "sql",
        "json" | "jsonc" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "xml" | "xaml" => "xml",
        "md" | "mdx" => "markdown",
        "tex" => "latex",
        "r" => "r",
        "jl" => "julia",
        "ex" | "exs" => "elixir",
        "erl" => "erlang",
        "hs" => "haskell",
        "ml" | "mli" => "ocaml",
        "clj" | "cljs" => "clojure",
        "scala" => "scala",
        "dart" => "dart",
        "zig" => "zig",
        "nim" => "nim",
        "pl" | "pm" => "perl",
        "m" | "mm" => "objective-c",
        "asm" | "s" => "assembly",
        "wgsl" | "glsl" | "hlsl" | "vert" | "frag" => "shader",
        "nix" => "nix",
        "tf" => "terraform",
        "graphql" | "gql" => "graphql",
        "proto" => "protobuf",
        "gd" => "gdscript",
        "sol" => "solidity",
        "dockerfile" => "dockerfile",
        "makefile" | "mk" => "make",
        "cmake" => "cmake",
        _ => return None,
    })
}

/// The skill `path` defines, when it is one's `SKILL.md`.
pub(crate) fn skill_of(path: &str) -> Option<&str> {
    let mut parts = path.rsplit(['/', '\\']);
    parts.next().filter(|n| n.eq_ignore_ascii_case("SKILL.md"))?;
    parts.next().filter(|n| !n.is_empty())
}
