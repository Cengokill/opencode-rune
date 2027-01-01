//! Every achievement, in the order the page lists them. A parent comes before its children.

use opencode_i18n::key;

use crate::catalog::{Achievement, Branch, Goal, Grade, Rule};
use crate::icons;
use crate::meter::Meter;

macro_rules! table {
    ($($branch:ident { $($id:literal $parent:literal $grade:ident $vis:ident $icon:ident ($goal:expr) $name:literal $how:literal)+ })+) => {
        pub static ALL: &[Achievement] = &[$($(Achievement {
            id: $id,
            parent: $parent,
            branch: Branch::$branch,
            grade: Grade::$grade,
            secret: table!(@secret $vis),
            extra: table!(@extra $vis),
            icon: &icons::$icon,
            goal: $goal,
            name: key!($name),
            how: key!($how),
        },)+)+];
    };
    (@secret secret) => { true };
    (@secret $other:ident) => { false };
    (@extra extra) => { true };
    (@extra $other:ident) => { false };
}

const fn reach(meter: Meter, target: u64) -> Goal {
    Goal::Reach(meter, target)
}

table! {
    Start {
        "hello" "" Task open TERMINAL (Goal::Once) "rune.achievements.hello.name" "rune.achievements.hello.how"
        "attente" "hello" Task open HOURGLASS (reach(Meter::Queued, 1)) "rune.achievements.attente.name" "rune.achievements.attente.how"
        "projet" "hello" Task open FOLDER_OPEN (Goal::Once) "rune.achievements.projet.name" "rune.achievements.projet.how"
        "projets5" "projet" Objective open MAP (reach(Meter::Projects, 5)) "rune.achievements.projets5.name" "rune.achievements.projets5.how"
        "projets15" "projets5" Challenge open BUILDING_2 (reach(Meter::Projects, 15)) "rune.achievements.projets15.name" "rune.achievements.projets15.how"
        "palette" "hello" Task open WAND (Goal::Once) "rune.achievements.palette.name" "rune.achievements.palette.how"
        "raccourcis10" "palette" Objective open KEYBOARD (reach(Meter::Shortcuts, 10)) "rune.achievements.raccourcis10.name" "rune.achievements.raccourcis10.how"
        "raccourcis25" "raccourcis10" Challenge open PIANO (reach(Meter::Shortcuts, 25)) "rune.achievements.raccourcis25.name" "rune.achievements.raccourcis25.how"
        "image" "hello" Task open IMAGE (Goal::Once) "rune.achievements.image.name" "rune.achievements.image.how"
        "fichier" "image" Task open PAPERCLIP (Goal::Once) "rune.achievements.fichier.name" "rune.achievements.fichier.how"
        "valise" "fichier" Objective open LUGGAGE (Goal::Once) "rune.achievements.valise.name" "rune.achievements.valise.how"
        "mention" "hello" Task open AT_SIGN (Goal::Once) "rune.achievements.mention.name" "rune.achievements.mention.how"
        "reformule" "hello" Task extra SPARKLES (Goal::Once) "rune.achievements.reformule.name" "rune.achievements.reformule.how"
        "modele" "hello" Task open SHUFFLE (Goal::Once) "rune.achievements.modele.name" "rune.achievements.modele.how"
        "modeles5" "modele" Objective open WINE (reach(Meter::Models, 5)) "rune.achievements.modeles5.name" "rune.achievements.modeles5.how"
        "modeles15" "modeles5" Challenge open GRAPE (reach(Meter::Models, 15)) "rune.achievements.modeles15.name" "rune.achievements.modeles15.how"
        "effort" "modele" Task open BRAIN (Goal::Once) "rune.achievements.effort.name" "rune.achievements.effort.how"
        "dictee" "hello" Objective open MIC (Goal::Once) "rune.achievements.dictee.name" "rune.achievements.dictee.how"
    }
    Context {
        "jauge" "" Task open GAUGE (Goal::Once) "rune.achievements.jauge.name" "rune.achievements.jauge.how"
        "compact" "jauge" Task open PACKAGE (Goal::Once) "rune.achievements.compact.name" "rune.achievements.compact.how"
        "auto" "compact" Task open WAVES (Goal::Once) "rune.achievements.auto.name" "rune.achievements.auto.how"
        "compact3" "compact" Objective open BOX (reach(Meter::Compactions, 3)) "rune.achievements.compact3.name" "rune.achievements.compact3.how"
        "compact10" "compact3" Challenge open ORBIT (reach(Meter::Compactions, 10)) "rune.achievements.compact10.name" "rune.achievements.compact10.how"
        "prevoyant" "compact" Objective open UMBRELLA (Goal::Once) "rune.achievements.prevoyant.name" "rune.achievements.prevoyant.how"
        "fork" "jauge" Task open GIT_FORK (Goal::Once) "rune.achievements.fork.name" "rune.achievements.fork.how"
        "fork3" "fork" Objective open SPLIT (reach(Meter::Forks, 3)) "rune.achievements.fork3.name" "rune.achievements.fork3.how"
        "fork4" "fork3" Challenge open INFINITY (reach(Meter::ForkDepth, 3)) "rune.achievements.fork4.name" "rune.achievements.fork4.how"
        "undo" "jauge" Task open UNDO_2 (Goal::Once) "rune.achievements.undo.name" "rune.achievements.undo.how"
        "redo" "undo" Task open REDO_2 (Goal::Once) "rune.achievements.redo.name" "rune.achievements.redo.how"
        "btw" "jauge" Task open MESSAGE_CIRCLE_QUESTION (reach(Meter::Asides, 1)) "rune.achievements.btw.name" "rune.achievements.btw.how"
        "btw10" "btw" Objective open MESSAGES_SQUARE (reach(Meter::Asides, 10)) "rune.achievements.btw10.name" "rune.achievements.btw10.how"
        "nom" "jauge" Task open TAG (Goal::Once) "rune.achievements.nom.name" "rune.achievements.nom.how"
        "export" "nom" Task open ARCHIVE (Goal::Once) "rune.achievements.export.name" "rune.achievements.export.how"
        "citer" "jauge" Task open QUOTE (Goal::Once) "rune.achievements.citer.name" "rune.achievements.citer.how"
    }
    Agents {
        "outil" "" Task open HAMMER (Goal::Once) "rune.achievements.outil.name" "rune.achievements.outil.how"
        "deleguer" "outil" Task open USER_PLUS (reach(Meter::Subagents, 1)) "rune.achievements.deleguer.name" "rune.achievements.deleguer.how"
        "brigade" "deleguer" Objective open USERS (reach(Meter::Subagents, 3)) "rune.achievements.brigade.name" "rune.achievements.brigade.how"
        "symphonie" "brigade" Challenge open MUSIC (reach(Meter::Subagents, 8)) "rune.achievements.symphonie.name" "rune.achievements.symphonie.how"
        "outils8" "outil" Objective open WRENCH (reach(Meter::Tools, 8)) "rune.achievements.outils8.name" "rune.achievements.outils8.how"
        "kungfu" "outil" Task open SWORDS (Goal::Once) "rune.achievements.kungfu.name" "rune.achievements.kungfu.how"
        "forge" "kungfu" Objective open ANVIL (Goal::Once) "rune.achievements.forge.name" "rune.achievements.forge.how"
        "forge5" "forge" Challenge open SHIELD (reach(Meter::OwnSkills, 5)) "rune.achievements.forge5.name" "rune.achievements.forge5.how"
        "mcp" "outil" Task open PLUG (reach(Meter::McpServers, 1)) "rune.achievements.mcp.name" "rune.achievements.mcp.how"
        "mcp5" "mcp" Objective open CABLE (reach(Meter::McpServers, 5)) "rune.achievements.mcp5.name" "rune.achievements.mcp5.how"
        "question" "outil" Task open CIRCLE_HELP (Goal::Once) "rune.achievements.question.name" "rune.achievements.question.how"
        "permission" "outil" Task open KEY_ROUND (Goal::Once) "rune.achievements.permission.name" "rune.achievements.permission.how"
        "refus" "permission" Task open OCTAGON_X (Goal::Once) "rune.achievements.refus.name" "rune.achievements.refus.how"
        "but" "outil" Task open FLAG (Goal::Once) "rune.achievements.but.name" "rune.achievements.but.how"
        "but1" "but" Objective open TARGET (Goal::Once) "rune.achievements.but1.name" "rune.achievements.but1.how"
        "reveil" "but" Objective open ALARM_CLOCK (Goal::Once) "rune.achievements.reveil.name" "rune.achievements.reveil.how"
        "plan" "outil" Objective extra LIST_TODO (Goal::Once) "rune.achievements.plan.name" "rune.achievements.plan.how"
        "architecte" "plan" Task extra DRAFTING_COMPASS (Goal::Once) "rune.achievements.architecte.name" "rune.achievements.architecte.how"
        "etapes" "plan" Challenge extra CLIPBOARD_CHECK (Goal::Once) "rune.achievements.etapes.name" "rune.achievements.etapes.how"
        "boite" "outil" Task extra POCKET_KNIFE (Goal::Once) "rune.achievements.boite.name" "rune.achievements.boite.how"
        "virage" "outil" Task open SIGNPOST (Goal::Once) "rune.achievements.virage.name" "rune.achievements.virage.how"
        "file" "virage" Objective open TICKET (reach(Meter::Queued, 3)) "rune.achievements.file.name" "rune.achievements.file.how"
    }
    Code {
        "pierre" "" Task open BRICK_WALL (Goal::Once) "rune.achievements.pierre.name" "rune.achievements.pierre.how"
        "revue" "pierre" Task open EYE (Goal::Once) "rune.achievements.revue.name" "rune.achievements.revue.how"
        "lynx" "revue" Objective open SCAN_EYE (Goal::Once) "rune.achievements.lynx.name" "rune.achievements.lynx.how"
        "vide" "pierre" Objective open ERASER (reach(Meter::ReplyCut, 100)) "rune.achievements.vide.name" "rune.achievements.vide.how"
        "minimal" "vide" Challenge open MINUS (reach(Meter::TalkCut, 1_000)) "rune.achievements.minimal.name" "rune.achievements.minimal.how"
        "chirurgien" "pierre" Objective open SLICE (Goal::Once) "rune.achievements.chirurgien.name" "rune.achievements.chirurgien.how"
        "poly" "pierre" Objective open LANGUAGES (reach(Meter::Languages, 5)) "rune.achievements.poly.name" "rune.achievements.poly.how"
        "babel" "poly" Challenge open CASTLE (reach(Meter::Languages, 15)) "rune.achievements.babel.name" "rune.achievements.babel.how"
        "worktree" "pierre" Task open GIT_BRANCH (Goal::Once) "rune.achievements.worktree.name" "rune.achievements.worktree.how"
        "jardin" "worktree" Objective open TREES (reach(Meter::Worktrees, 3)) "rune.achievements.jardin.name" "rune.achievements.jardin.how"
        "terminal" "pierre" Task open SQUARE_TERMINAL (Goal::Once) "rune.achievements.terminal.name" "rune.achievements.terminal.how"
        "bang" "terminal" Task open ZAP (Goal::Once) "rune.achievements.bang.name" "rune.achievements.bang.how"
        "vert" "pierre" Objective open CIRCLE_CHECK_BIG (Goal::Once) "rune.achievements.vert.name" "rune.achievements.vert.how"
        "phenix" "vert" Challenge open FLAME (Goal::Once) "rune.achievements.phenix.name" "rune.achievements.phenix.how"
        "chantier" "pierre" Challenge open CONSTRUCTION (reach(Meter::TalkFiles, 50)) "rune.achievements.chantier.name" "rune.achievements.chantier.how"
    }
    Workshop {
        "reglages" "" Task open SETTINGS (Goal::Once) "rune.achievements.reglages.name" "rune.achievements.reglages.how"
        "theme" "reglages" Task open PAINTBRUSH (Goal::Once) "rune.achievements.theme.name" "rune.achievements.theme.how"
        "theme10" "theme" Objective open SHIRT (reach(Meter::Themes, 10)) "rune.achievements.theme10.name" "rune.achievements.theme10.how"
        "theme48" "theme10" Challenge open RAINBOW (reach(Meter::Themes, 48)) "rune.achievements.theme48.name" "rune.achievements.theme48.how"
        "cameleon" "theme" Task open SUN_MOON (Goal::Once) "rune.achievements.cameleon.name" "rune.achievements.cameleon.how"
        "dj" "reglages" Task open DISC_3 (Goal::Once) "rune.achievements.dj.name" "rune.achievements.dj.how"
        "sonperso" "dj" Task open MUSIC (Goal::Once) "rune.achievements.sonperso.name" "rune.achievements.sonperso.how"
        "touche" "reglages" Objective open RULER (Goal::Once) "rune.achievements.touche.name" "rune.achievements.touche.how"
        "onglets10" "reglages" Objective open GALLERY_HORIZONTAL_END (reach(Meter::Tabs, 10)) "rune.achievements.onglets10.name" "rune.achievements.onglets10.how"
        "onglets30" "onglets10" Challenge open MEMORY_STICK (reach(Meter::Tabs, 30)) "rune.achievements.onglets30.name" "rune.achievements.onglets30.how"
        "groupe" "onglets10" Task open FOLDERS (Goal::Once) "rune.achievements.groupe.name" "rune.achievements.groupe.how"
        "large" "onglets10" Task open SAILBOAT (Goal::Once) "rune.achievements.large.name" "rune.achievements.large.how"
        "web" "reglages" Task open GLOBE (Goal::Once) "rune.achievements.web.name" "rune.achievements.web.how"
        "pilote" "web" Objective open MOUSE_POINTER_CLICK (Goal::Once) "rune.achievements.pilote.name" "rune.achievements.pilote.how"
        "cravate" "reglages" Task open BRIEFCASE (Goal::Once) "rune.achievements.cravate.name" "rune.achievements.cravate.how"
        "telephone" "reglages" Objective open SMARTPHONE (Goal::Once) "rune.achievements.telephone.name" "rune.achievements.telephone.how"
        "ssh" "telephone" Objective open SATELLITE_DISH (Goal::Once) "rune.achievements.ssh.name" "rune.achievements.ssh.how"
    }
    Endurance {
        "tour" "" Task open CIRCLE_PLAY (Goal::Once) "rune.achievements.tour.name" "rune.achievements.tour.how"
        "s10" "tour" Task open COFFEE (reach(Meter::Talks, 10)) "rune.achievements.s10.name" "rune.achievements.s10.how"
        "s100" "s10" Objective open BEER (reach(Meter::Talks, 100)) "rune.achievements.s100.name" "rune.achievements.s100.how"
        "s1000" "s100" Challenge open LANDMARK (reach(Meter::Talks, 1_000)) "rune.achievements.s1000.name" "rune.achievements.s1000.how"
        "j7" "tour" Task open CALENDAR_DAYS (reach(Meter::Days, 7)) "rune.achievements.j7.name" "rune.achievements.j7.how"
        "j30" "j7" Objective open MOON (reach(Meter::Days, 30)) "rune.achievements.j30.name" "rune.achievements.j30.how"
        "j100" "j30" Challenge open CROWN (reach(Meter::Days, 100)) "rune.achievements.j100.name" "rune.achievements.j100.how"
        "m1" "tour" Objective open COINS (reach(Meter::Tokens, 1_000_000)) "rune.achievements.m1.name" "rune.achievements.m1.how"
        "g1" "m1" Challenge open GEM (reach(Meter::Tokens, 1_000_000_000)) "rune.achievements.g1.name" "rune.achievements.g1.how"
        "cache" "m1" Objective open RECYCLE (Goal::Once) "rune.achievements.cache.name" "rune.achievements.cache.how"
        "l10" "tour" Objective open WAREHOUSE (reach(Meter::LinesAdded, 10_000)) "rune.achievements.l10.name" "rune.achievements.l10.how"
        "l100" "l10" Challenge open CHURCH (reach(Meter::LinesAdded, 100_000)) "rune.achievements.l100.name" "rune.achievements.l100.how"
        "fusee" "tour" Task open ROCKET (Goal::Once) "rune.achievements.fusee.name" "rune.achievements.fusee.how"
        "vol" "tour" Objective open PLANE (reach(Meter::ReplyMinutes, 30)) "rune.achievements.vol.name" "rune.achievements.vol.how"
        "marathon" "vol" Challenge open MEDAL (reach(Meter::ReplyMinutes, 120)) "rune.achievements.marathon.name" "rune.achievements.marathon.how"
    }
    Meanwhile {
        "touriste" "" Task open CAMERA (Goal::Once) "rune.achievements.touriste.name" "rune.achievements.touriste.how"
        "logo" "touriste" Task open GHOST (Goal::Once) "rune.achievements.logo.name" "rune.achievements.logo.how"
        "briques" "logo" Task open JOYSTICK (Goal::Once) "rune.achievements.briques.name" "rune.achievements.briques.how"
        "briques1" "briques" Objective open DUMBBELL (reach(Meter::BrickScore, 1_000)) "rune.achievements.briques1.name" "rune.achievements.briques1.how"
        "combo" "briques1" Objective open CHEVRONS_UP (reach(Meter::Combo, 8)) "rune.achievements.combo.name" "rune.achievements.combo.how"
        "mur" "combo" Challenge open TROPHY (Goal::Once) "rune.achievements.mur.name" "rune.achievements.mur.how"
        "nuit" "logo" Task open BED (Goal::Once) "rune.achievements.nuit.name" "rune.achievements.nuit.how"
        "double" "touriste" Task open COPY (reach(Meter::Running, 2)) "rune.achievements.double.name" "rune.achievements.double.how"
        "jongleur" "double" Objective open CIRCLE_DOT (reach(Meter::Running, 4)) "rune.achievements.jongleur.name" "rune.achievements.jongleur.how"
        "pieuvre" "jongleur" Challenge open SHELL (reach(Meter::Running, 8)) "rune.achievements.pieuvre.name" "rune.achievements.pieuvre.how"
        "cafe" "touriste" Task open CUP_SODA (Goal::Once) "rune.achievements.cafe.name" "rune.achievements.cafe.how"
        "sieste" "cafe" Objective open ARMCHAIR (Goal::Once) "rune.achievements.sieste.name" "rune.achievements.sieste.how"
        "pensees" "touriste" Task open LIGHTBULB (Goal::Once) "rune.achievements.pensees.name" "rune.achievements.pensees.how"
        "bientot" "touriste" Objective open REFRESH_CW (reach(Meter::Visits, 10)) "rune.achievements.bientot.name" "rune.achievements.bientot.how"
        "zen" "bientot" Objective open FLOWER_2 (Goal::Once) "rune.achievements.zen.name" "rune.achievements.zen.how"
        "stop" "touriste" Task open HAND (Goal::Once) "rune.achievements.stop.name" "rune.achievements.stop.how"
        "non" "stop" Objective open TIMER (Goal::Once) "rune.achievements.non.name" "rune.achievements.non.how"
    }
    Secrets {
        "curieux" "" Task open SEARCH (Goal::Once) "rune.achievements.curieux.name" "rune.achievements.curieux.how"
        "branche" "curieux" Objective open APPLE (Goal::Rule(Rule::Branch)) "rune.achievements.branche.name" "rune.achievements.branche.how"
        "platine" "branche" Challenge open AWARD (Goal::Rule(Rule::Visible)) "rune.achievements.platine.name" "rune.achievements.platine.how"
        "apres" "platine" Challenge secret SUNRISE (Goal::Rule(Rule::Everything)) "rune.achievements.apres.name" "rune.achievements.apres.how"
        "hibou" "curieux" Task secret BIRD (Goal::Once) "rune.achievements.hibou.name" "rune.achievements.hibou.how"
        "coq" "hibou" Task secret EGG (Goal::Once) "rune.achievements.coq.name" "rune.achievements.coq.how"
        "vendredi" "curieux" Objective secret BOMB (Goal::Once) "rune.achievements.vendredi.name" "rune.achievements.vendredi.how"
        "merci" "curieux" Task secret HEART (reach(Meter::Thanks, 1)) "rune.achievements.merci.name" "rune.achievements.merci.how"
        "merci50" "merci" Objective secret HEART_HANDSHAKE (reach(Meter::Thanks, 50)) "rune.achievements.merci50.name" "rune.achievements.merci50.how"
        "deja" "curieux" Task secret CAT (Goal::Once) "rune.achievements.deja.name" "rune.achievements.deja.how"
        "roman" "curieux" Task secret SCROLL_TEXT (Goal::Once) "rune.achievements.roman.name" "rune.achievements.roman.how"
        "ok" "roman" Challenge secret FEATHER (Goal::Once) "rune.achievements.ok.name" "rune.achievements.ok.how"
        "h42" "curieux" Objective secret DICES (Goal::Once) "rune.achievements.h42.name" "rune.achievements.h42.how"
        "e404" "curieux" Task secret UNPLUG (Goal::Once) "rune.achievements.e404.name" "rune.achievements.e404.how"
        "air" "curieux" Objective secret TENT_TREE (Goal::Once) "rune.achievements.air.name" "rune.achievements.air.how"
        "poisson" "curieux" Feat open FISH (Goal::Once) "rune.achievements.poisson.name" "rune.achievements.poisson.how"
        "oeufs" "poisson" Feat open BELL (Goal::Once) "rune.achievements.oeufs.name" "rune.achievements.oeufs.how"
        "citrouille" "oeufs" Feat open SKULL (Goal::Once) "rune.achievements.citrouille.name" "rune.achievements.citrouille.how"
        "cadeau" "citrouille" Feat open GIFT (Goal::Once) "rune.achievements.cadeau.name" "rune.achievements.cadeau.how"
        "fondateur" "curieux" Feat open COMPASS (Goal::Once) "rune.achievements.fondateur.name" "rune.achievements.fondateur.how"
        "an" "fondateur" Feat open CAKE (Goal::Once) "rune.achievements.an.name" "rune.achievements.an.how"
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
