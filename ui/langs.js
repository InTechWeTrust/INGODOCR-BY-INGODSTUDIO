// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// Document languages and their models: the choice on the home screen and the Models card in Settings. INGODOCR
// ships and downloads no model: the person downloads the files from each owner's page into the Models folder (on
// Android: picks them), and Rescan puts them in place.
'use strict';

const packTitle = (p) => (LANG === 'th' ? p.title_th : p.title_en);
const packMB = (p) => (p.size / 1048576).toFixed(1);
const packOf = (id) => (S.info.packs || []).find((p) => p.lang === id);

async function reloadPacks() {
  S.info.packs = await call('packs_state');
}

/// Chooses the document language; a language whose model is not in place points to the Models card.
async function chooseLang(id) {
  const p = packOf(id);
  if (!p) return;
  if (!p.installed) {
    toast(t('model_need', { name: packTitle(p) }), '', { list: [[t('go_models'), () => go('settings', 'packs'), true]] }, true);
    return;
  }
  await saveSettings({ doc_lang: id });
  if (S.view === 'home') go('home');
}

async function removePack(id) {
  const p = packOf(id);
  if (!confirm(t('confirm_remove_pack', { name: packTitle(p) }))) return;
  try {
    const r = await call('pack_remove', { id });
    S.info.packs = r.packs; S.settings = r.settings;
    await refresh();
    redrawPacks();
  } catch (e) { fail(e); }
}

function redrawPacks() {
  if (S.view === 'home') go('home');
  const card = $('#packs');
  if (card) card.replaceWith(packsCard());
}

/// Says what a rescan did, then shows the new state.
async function afterScan(r) {
  if (!r) return;
  S.info.packs = r.packs;
  const name = (id) => { const p = packOf(id); return p ? packTitle(p) : id; };
  const said = [];
  for (const id of r.installed) said.push(t('model_in', { name: name(id) }));
  for (const w of r.waiting) said.push(t('model_missing', { name: name(w.lang), files: w.missing.join(', ') }));
  if (r.unknown.length) said.push(t('model_unknown', { n: r.unknown.length, files: r.unknown.slice(0, 4).join(', ') + (r.unknown.length > 4 ? ' …' : '') }));
  toast(said.length ? said.join(' · ') : t('model_nothing'), r.waiting.length ? 'error' : '', null, r.waiting.length > 0);
  await refresh();
  redrawPacks();
}

async function scanModels() {
  try { await afterScan(await call('models_scan')); } catch (e) { fail(e); }
}

/// Windows: the system's file dialog; Android: its file picker (bytes, copied one by one).
function addModelFiles() {
  if (!S.info.mobile) {
    call('models_add').then(afterScan).catch(fail);
    return;
  }
  const input = h('input', { type: 'file' });
  input.multiple = true;
  input.onchange = async () => {
    try {
      for (const f of input.files) await call('models_import', { name: f.name, data: await base64Of(f) });
      await afterScan(await call('models_scan'));
    } catch (e) { fail(e); }
  };
  input.click();
}

const openPage = (url) => call('open_model_page', { url }).catch(fail);

/// The language chips under the home screen's buttons.
function langRow() {
  const cur = S.settings.doc_lang;
  return h('div', { class: 'langs' }, h('span', { class: 'muted' }, t('doc_lang') + ':'),
    (S.info.packs || []).map((p) => h('button', {
      class: 'small' + (p.lang === cur ? ' primary' : ''), title: p.credit, onclick: () => chooseLang(p.lang),
    }, packTitle(p), p.installed ? null : ' ⚠')));
}

/// Settings: the Models folder and every model, in place or still to download.
function packsCard() {
  const cur = S.settings.doc_lang;
  const mobile = S.info.mobile;
  return h('div', { class: 'card field', id: 'packs' }, h('div', { class: 'label' }, t('models')),
    h('div', { class: 'muted' }, t(mobile ? 'models_help_phone' : 'models_help')),
    mobile ? null : h('div', { class: 'row' }, h('input', { value: S.info.models_dir || '', readonly: true, style: 'flex:1;min-width:0' })),
    h('div', { class: 'row' },
      mobile ? null : h('button', { onclick: () => call('show_in_folder', { path: S.info.models_dir }).catch(fail) }, t('folder')),
      h('button', { onclick: addModelFiles }, t('add_model_files')),
      h('button', { class: 'primary', onclick: scanModels }, t('rescan'))),
    (S.info.packs || []).map((p) => {
      const state = p.installed ? t('installed') : t('model_not_yet', { n: p.files.length, mb: packMB(p) });
      return h('div', { class: 'item', 'data-pack': p.lang },
        h('div', {}, h('div', { class: 'name' }, packTitle(p), p.lang === cur && p.installed ? ' ✓' : ''), h('div', { class: 'meta' }, state + ' · ' + p.credit)),
        h('div', { class: 'btns' },
          p.installed && p.lang !== cur ? h('button', { class: 'small primary', onclick: () => chooseLang(p.lang).then(redrawPacks) }, t('use_this')) : null,
          h('button', { class: 'small' + (p.installed ? '' : ' primary'), onclick: () => openPage(p.page) }, t('model_page')),
          p.installed ? h('button', { class: 'small danger', onclick: () => removePack(p.lang) }, t('remove_pack')) : null),
        p.installed ? null : h('div', { class: 'meta', style: 'grid-column:1/-1' }, t('model_files') + ' ',
          p.files.flatMap((f, i) => [i ? ', ' : '', h('a', { href: '#', onclick: (e) => { e.preventDefault(); openPage(f.url); } }, f.name)])));
    }));
}
