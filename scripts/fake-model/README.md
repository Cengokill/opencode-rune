# Faux modèle de démonstration

Serveur compatible OpenAI (`server.mjs`, port 11499, modèle `fake-agent`) qui répond avec des phrases
préparées, sans charger de vrai modèle. `launch.ps1` le démarre, injecte le fournisseur `fake` via
`OPENCODE_CONFIG_CONTENT` et lance `target/release/opencode-desktop.exe` ; il arrête le serveur à la fermeture.

    pwsh scripts/fake-model/launch.ps1 [-Mode mixed|ok|unknown] [-Isolated]

Si l'appli tourne déjà, son serveur est réutilisé et ignore l'injection : fermez-la d'abord.

Mots-clés du dernier message : `lent` (~40 tok/s), `raisonne` (bloc de raisonnement), `long` (titres, liste, code,
tableau large), `tableau`, `erreur` (HTTP 500). Sinon : phrase au hasard (`mixed`), « OK » (`ok`) ou « Je ne sais pas. » (`unknown`).
