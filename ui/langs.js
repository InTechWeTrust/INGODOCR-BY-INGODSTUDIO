// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// Document languages: the choice on the home screen, the language packs card in Settings, and pack downloads
// (one at a time, progress from the app's "pack" events).
'use strict';

const packTitle = (p) => (LANG === 'th' ? p.title_th : p.title_en);
const packMB = (p) => (p.size / 1048576).toFixed(0);
const packOf = (id) => (S.info.packs || []).find((p) => p.lang === id);

async function reloadPacks() {
  S.info.packs = await call('packs_state');
}

/// Chooses the document language; a language that is not installed offers its download first.
async function chooseLang(id) {
  const p = packOf(id);
  if (!p) return;
  if (!p.installed) {
    toast(t('pack_need', { name: packTitle(p), mb: packMB(p) }), '', { list: [[t('download_mb', { mb: packMB(p) }), () => installPack(id, true), true]] }, true);
    return;
  }
  await saveSettings({ doc_lang: id });
  if (S.view === 'home') go('home');
}

async function installPack(id, thenChoose) {
  try {
    await call('pack_install', { id });
    S.packChoose = thenChoose ? id : null;
    await reloadPacks();
    redrawPacks();
  } catch (e) { fail(e); }
}

async function removePack(id) {
  const p = packOf(id);
  if (!confirm(t('confirm_remove_pack', { name: packTitle(p) }))) return;
  try {
    const r = await call('pack_remove', { id });
    S.info.packs = r.packs; S.settings = r.settings;
    redrawPacks();
  } catch (e) { fail(e); }
}

function redrawPacks() {
  if (S.view === 'home') go('home');
  const card = $('#packs');
  if (card) card.replaceWith(packsCard());
}

async function onPack(ev) {
  const p = packOf(ev.lang);
  if (ev.state === 'downloading') {
    if (p) p.downloading = { done: ev.done, total: ev.total };
    const bar = document.querySelector(`[data-pack="${ev.lang}"] .bar i`);
    if (bar) { bar.style.width = Math.round((100 * ev.done) / Math.max(1, ev.total)) + '%'; return; }
    redrawPacks();
    return;
  }
  await reloadPacks();
  const name = p ? packTitle(p) : ev.lang;
  if (ev.state === 'done') {
    toast(t('pack_done', { name }));
    if (S.packChoose === ev.lang) await saveSettings({ doc_lang: ev.lang });
  } else if (ev.state === 'failed') toast(t('pack_failed', { name, err: ev.error }), 'error');
  S.packChoose = null;
  redrawPacks();
}

/// The language chips under the home screen's buttons.
function langRow() {
  const cur = S.settings.doc_lang;
  return h('div', { class: 'langs' }, h('span', { class: 'muted' }, t('doc_lang') + ':'),
    (S.info.packs || []).map((p) => h('button', {
      class: 'small' + (p.lang === cur ? ' primary' : ''), title: p.credit, onclick: () => chooseLang(p.lang),
    }, packTitle(p), p.installed ? null : (p.downloading ? ' ⏳' : ' ⇣'))));
}

/// Settings: every language, installed or downloadable.
function packsCard() {
  const cur = S.settings.doc_lang;
  return h('div', { class: 'card field', id: 'packs' }, h('div', { class: 'label' }, t('doc_lang')), h('div', { class: 'muted' }, t('pack_help')),
    (S.info.packs || []).map((p) => {
      const d = p.downloading;
      const state = p.builtin ? t('builtin') : p.installed ? t('installed') : d ? t('downloading') : packMB(p) + ' MB';
      return h('div', { class: 'item', 'data-pack': p.lang },
        h('div', {}, h('div', { class: 'name' }, packTitle(p), p.lang === cur ? ' ✓' : ''), h('div', { class: 'meta' }, state + ' · ' + p.credit)),
        h('div', { class: 'btns' },
          p.installed && p.lang !== cur ? h('button', { class: 'small primary', onclick: () => chooseLang(p.lang).then(redrawPacks) }, t('use_this')) : null,
          !p.installed && !d ? h('button', { class: 'small primary', onclick: () => installPack(p.lang, false) }, t('download_mb', { mb: packMB(p) })) : null,
          d ? h('button', { class: 'small', onclick: () => call('pack_cancel') }, t('cancel')) : null,
          p.installed && !p.builtin ? h('button', { class: 'small danger', onclick: () => removePack(p.lang) }, t('remove_pack')) : null),
        d ? h('div', { class: 'bar' }, h('i', { style: `width:${Math.round((100 * d.done) / Math.max(1, d.total))}%` })) : null);
    }));
}
