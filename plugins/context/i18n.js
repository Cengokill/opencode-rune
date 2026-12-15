// Translations for the Context tab's own words (`locales/<lang>.json`, keys under `ctx.`).
// `init.js` hands over the I18n service once; every module then calls `tr("key", { arg })`.

let service = null;

function set(i18n) {
    service = i18n;
}

function tr(key, args) {
    return service === null ? key : service.T(`ctx.${key}`, args);
}

function locale() {
    return service === null ? "" : service.Locale().id;
}

module.exports = { set, tr, locale };
