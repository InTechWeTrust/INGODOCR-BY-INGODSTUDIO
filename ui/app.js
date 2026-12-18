// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// The shell: state, events from the app, navigation, the home screen, toasts, the phone QR and Ctrl+V.
'use strict';
const T = window.__TAURI__;
const call = (cmd, args) => T.core.invoke(cmd, args || {});
const $ = (sel, root) => (root || document).querySelector(sel);
const S = { info: null, settings: null, jobs: [], docs: [], view: 'home', doc: null, phone: null };

function h(tag, attrs, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
    else if (k === 'class') el.className = v;
    else if (k === 'html') el.innerHTML = v;
    else el.setAttribute(k, v === true ? '' : v);
  }
  for (const kid of kids.flat()) if (kid != null && kid !== false) el.append(kid.nodeType ? kid : String(kid));
  return el;
}

function toast(text, kind, buttons, sticky) {
  const box = h('div', { class: 'toast ' + (kind || '') });
  const close = () => box.remove();
  box.append(h('div', { class: 'top' }, h('p', {}, text), h('button', { class: 'x', 'aria-label': 'close', onclick: () => { close(); buttons && buttons.onclose && buttons.onclose(); } }, '✕')));
  if (buttons && buttons.list) box.append(h('div', { class: 'row' }, buttons.list.map(([label, fn, primary]) => h('button', { class: 'small' + (primary ? ' primary' : ''), onclick: () => { close(); fn(); } }, label))));
  $('#toasts').append(box);
  if (!sticky) setTimeout(close, kind === 'error' ? 9000 : 4500);
  return box;
}
const fail = (e) => toast(String(e), 'error');

async function refresh() {
  const st = await call('app_state');
  S.info = st; S.settings = st.settings; S.jobs = st.jobs; S.docs = st.docs; S.phone = st.phone;
  LANG = S.settings.ui_lang;
  document.documentElement.classList.toggle('dark', S.settings.theme === 'dark');
  $('#ui-lang').value = LANG;
  applyWords();
  const ready = !!st.pack;
  $('#engine-dot').className = 'dot' + (ready ? ' ready' : '');
  $('#engine-text').textContent = ready ? t('engine_ready', { device: S.settings.mode === 'gpu' ? t('gpu') : t('cpu') }) : t('engine_missing');
  if (!st.pack && !S.noPackSaid) { S.noPackSaid = true; toast(t('no_pack'), 'error', { list: [[t('go_models'), () => go('settings', 'packs'), true]] }, true); }
  if (!st.pdf_ready) toast(t('no_pdf'), 'error', null, true);
}

async function saveSettings(patch) {
  try {
    S.settings = await call('save_settings', { settings: Object.assign({}, S.settings, patch) });
    LANG = S.settings.ui_lang;
    return S.settings;
  } catch (e) { fail(e); throw e; }
}

function go(view, arg) {
  S.view = view;
  for (const b of document.querySelectorAll('nav [data-view]')) b.classList.toggle('active', b.dataset.view === view || (view === 'review' && b.dataset.view === 'docs'));
  const root = $('#view');
  root.replaceChildren();
  ({ home: renderHome, docs: renderDocs, review: renderReview, settings: renderSettings })[view](root, arg);
  root.parentElement.scrollTop = 0;
}

// ---------- home ----------
const ACTIVE = (j) => j.state === 'waiting' || j.state === 'reading';

function jobRow(j) {
  const pct = j.pages ? Math.round(100 * j.page / j.pages) : 0;
  return h('div', { class: 'item', 'data-job': j.id },
    h('div', {}, h('div', { class: 'name' }, j.name),
      h('div', { class: 'meta' }, (j.pages ? `${j.page}/${j.pages} · ` : '') + (j.lang && j.lang !== 'th' ? j.lang + ' · ' : '') + (j.device || '') + (j.outputs.length ? ' · ' + j.outputs.length + ' ' + t('exported', { n: '' }).trim() : ''))),
    h('div', { class: 'btns' }, h('span', { class: 'state ' + j.state }, t('st_' + j.state)),
      ACTIVE(j) ? h('button', { class: 'small', onclick: () => call('cancel_job', { id: j.id }) }, t('cancel')) : null,
      j.docs.length ? h('button', { class: 'small', onclick: () => go('review', j.docs[0]) }, t('view')) : null),
    ACTIVE(j) ? h('div', { class: 'bar' }, h('i', { style: `width:${pct}%` })) : null,
    j.error ? h('div', { class: 'err' }, j.error) : null);
}

function docRow(d) {
  const fmt = (f, label) => h('button', { class: 'small', onclick: () => exportDoc(d.id, [f]) }, label);
  return h('div', { class: 'item' },
    h('div', {}, h('div', { class: 'name', onclick: () => go('review', d.id), title: d.source }, d.name),
      h('div', { class: 'meta' }, [t('pages', { n: d.pages }), d.unsure ? t('unsure', { n: d.unsure }) : null, d.device, t('seconds', { s: d.seconds.toFixed(1) }), new Date(d.created * 1000).toLocaleString(LANG === 'th' ? 'th-TH' : 'en-GB')].filter(Boolean).join(' · '))),
    h('div', { class: 'btns' }, h('button', { class: 'small primary', onclick: () => go('review', d.id) }, t('view')),
      fmt('docx', 'Word'), fmt('xlsx', 'Excel'), fmt('pdf', 'PDF'),
      h('button', { class: 'small', onclick: () => copyDoc(d.id) }, t('copy')),
      d.exports.length && !S.info.mobile ? h('button', { class: 'small', onclick: () => call('show_in_folder', { path: d.exports[d.exports.length - 1] }).catch(fail) }, t('folder')) : null));
}

function renderHome(root) {
  const drop = h('div', { class: 'drop', id: 'drop', tabindex: 0, onclick: pickFiles, onkeydown: (e) => e.key === 'Enter' && pickFiles() },
    h('div', { class: 'ic' }, '⇣'), h('div', { class: 'big' }, t(S.info.mobile ? 'drop_big_phone' : 'drop_big')), S.info.mobile ? null : h('div', { class: 'muted' }, t('drop_small')));
  const jobs = S.jobs.slice().reverse().filter((j) => ACTIVE(j) || j.state === 'failed').slice(0, 30);
  root.append(h('h1', {}, t('home_title')), drop,
    S.info.mobile
      ? h('div', { class: 'actions' },
        h('button', { class: 'primary', onclick: () => pickOnPhone(false) }, t('open_files')),
        h('button', { onclick: () => pickOnPhone(true) }, t('camera')))
      : h('div', { class: 'actions' },
        h('button', { class: 'primary', onclick: pickFiles }, t('open_files')),
        h('button', { onclick: openPhone }, t('phone')),
        h('button', { onclick: () => go('settings', 'hot') }, t('hot_folder'))),
    langRow(),
    h('h2', {}, t('queue')), h('div', { class: 'list', id: 'jobs' }, jobs.length ? jobs.map(jobRow) : h('div', { class: 'empty' }, t('no_jobs'))),
    h('h2', {}, t('recent')), h('div', { class: 'list', id: 'recent' }, S.docs.length ? S.docs.slice(0, 12).map(docRow) : h('div', { class: 'empty' }, t('no_docs'))));
}

async function pickFiles() {
  if (S.info.mobile) return pickOnPhone(false);
  try { await call('pick_files'); } catch (e) { fail(e); }
}

const base64Of = (file) => new Promise((ok, bad) => { const r = new FileReader(); r.onload = () => ok(String(r.result).split(',')[1]); r.onerror = bad; r.readAsDataURL(file); });

// Android: the system's file picker or camera; the files come over as bytes (a picker gives no file paths there).
function pickOnPhone(camera) {
  const input = h('input', { type: 'file', accept: camera ? 'image/*' : 'image/*,application/pdf' });
  input.multiple = !camera;
  if (camera) input.setAttribute('capture', 'environment');
  input.onchange = async () => {
    for (const f of input.files) {
      try { await call('paste_picture', { name: f.name || 'camera', data: await base64Of(f) }); } catch (e) { fail(e); }
    }
  };
  input.click();
}

async function exportDoc(id, formats, quiet) {
  try {
    const files = await call('export_doc', { id, formats, folder: null });
    const acts = S.info.mobile ? [] : [[t('open'), () => call('open_path', { path: files[0] }).catch(fail), true], [t('folder'), () => call('show_in_folder', { path: files[0] }).catch(fail)]];
    if (!quiet) toast(t('exported', { n: files.length }) + '\n' + files.join('\n'), '', { list: acts });
    await reloadDocs();
    return files;
  } catch (e) { fail(e); return []; }
}

async function copyDoc(id, page) {
  try {
    const c = await call('copy_doc', { id, page: page == null ? null : page });
    await navigator.clipboard.write([new ClipboardItem({ 'text/html': new Blob([c.html], { type: 'text/html' }), 'text/plain': new Blob([c.text], { type: 'text/plain' }) })]);
    toast(t('copied'));
  } catch (e) { fail(e); }
}

async function reloadDocs() {
  const r = await call('list_docs');
  S.docs = r.docs; S.jobs = r.jobs;
  if (S.view === 'home') { const m = $('#view').parentElement.scrollTop; go('home'); $('#view').parentElement.scrollTop = m; }
  if (S.view === 'docs' && !$('#doc-search').value) go('docs');
}

function onJob(j) {
  const i = S.jobs.findIndex((x) => x.id === j.id);
  if (i >= 0) S.jobs[i] = j; else S.jobs.push(j);
  if (S.view !== 'home') return;
  const list = $('#jobs');
  if (!list) return;
  const old = list.querySelector(`[data-job="${j.id}"]`);
  const show = ACTIVE(j) || j.state === 'failed';
  if (old && show) old.replaceWith(jobRow(j));
  else if (old) old.remove();
  else if (show) { list.querySelector('.empty')?.remove(); list.prepend(jobRow(j)); }
  if (!list.children.length) list.append(h('div', { class: 'empty' }, t('no_jobs')));
}

// ---------- phone ----------
async function openPhone() {
  let p;
  try { p = await call('phone_start'); } catch (e) { return fail(e); }
  S.phone = p;
  const got = h('div', { class: 'muted', id: 'phone-got' }, '');
  const modal = h('div', { class: 'modal', onclick: (e) => e.target === modal && modal.remove() },
    h('div', { class: 'card' }, h('h2', {}, t('phone_title')), h('p', {}, t('phone_help')),
      h('div', { class: 'qr', html: p.qr_svg }), h('code', {}, p.url), got,
      h('div', { class: 'row' }, h('button', { class: 'primary', onclick: () => modal.remove() }, t('close')),
        h('button', { onclick: () => { call('phone_stop'); S.phone = null; modal.remove(); } }, t('phone_stop')))));
  document.body.append(modal);
}

// ---------- paste (Ctrl+V) ----------
document.addEventListener('paste', async (e) => {
  if (e.target.closest('input,textarea')) return;
  for (const item of e.clipboardData.items) {
    if (!item.type.startsWith('image/')) continue;
    const file = item.getAsFile();
    try { await call('paste_picture', { name: 'clipboard', data: await base64Of(file) }); } catch (err) { fail(err); }
    e.preventDefault();
    return;
  }
});

// ---------- the one-time brain notice ----------
async function brainNotice() {
  const s = S.settings;
  if (s.brain_notice_closed || s.brain.provider !== 'off') return;
  const url = s.brain.local_url;
  const found = await call('brain_probe', { url }).catch(() => false);
  const closeForGood = () => saveSettings({ brain_notice_closed: true });
  const list = found
    ? [[t('use_local'), async () => { await saveSettings({ brain: Object.assign({}, s.brain, { provider: 'local' }), brain_notice_closed: true }); updateGodoHead(); toast(t('saved')); }, true],
       [t('use_chatgpt'), () => go('settings', 'brain')]]
    : [[t('use_chatgpt'), () => go('settings', 'brain'), true], [t('go_settings'), () => go('settings', 'brain')]];
  toast(found ? t('notice_local', { url }) : t('notice_none'), '', { list, onclose: closeForGood }, true);
}

// ---------- start ----------
window.addEventListener('DOMContentLoaded', async () => {
  for (const b of document.querySelectorAll('nav [data-view]')) b.onclick = () => go(b.dataset.view);
  $('#ui-lang').onchange = async (e) => { await saveSettings({ ui_lang: e.target.value }); applyWords(); updateGodoHead(); go(S.view === 'review' ? 'docs' : S.view); };
  $('#theme').onclick = async () => { await saveSettings({ theme: S.settings.theme === 'dark' ? 'light' : 'dark' }); document.documentElement.classList.toggle('dark', S.settings.theme === 'dark'); };
  window.addEventListener('dragover', (e) => { e.preventDefault(); $('#drop')?.classList.add('over'); });
  window.addEventListener('dragleave', () => $('#drop')?.classList.remove('over'));
  window.addEventListener('drop', (e) => { e.preventDefault(); $('#drop')?.classList.remove('over'); });
  await T.event.listen('job', (e) => onJob(e.payload));
  await T.event.listen('docs', () => reloadDocs());
  await T.event.listen('notice', (e) => toast(e.payload.kind === 'gpu_fallback' ? t('gpu_fallback') : e.payload.detail || String(e.payload.kind), e.payload.kind === 'error' ? 'error' : ''));
  await T.event.listen('phone', (e) => { const g = $('#phone-got'); if (g) g.textContent = t('phone_got', { n: e.payload.received }); });
  try { await refresh(); } catch (e) { fail(e); }
  go('home');
  initGodo();
  brainNotice();
});
