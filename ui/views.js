// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// Documents, the review screen (page picture with line boxes beside editable lines) and Settings.
'use strict';

// ---------- documents ----------
function renderDocs(root) {
  const list = h('div', { class: 'list' });
  const show = () => list.replaceChildren(...(S.docs.length ? S.docs.map(docRow) : [h('div', { class: 'empty' }, t('no_docs'))]));
  let timer;
  const search = h('input', { id: 'doc-search', type: 'search', placeholder: t('search'), style: 'width:100%;margin-bottom:12px',
    oninput: () => { clearTimeout(timer); timer = setTimeout(run, 250); } });
  async function run() {
    const q = search.value.trim();
    if (!q) return show();
    const hits = await call('search_docs', { query: q });
    list.replaceChildren(h('div', { class: 'muted' }, t('hits', { n: hits.length })),
      ...hits.map((x) => h('div', { class: 'item' }, h('div', {}, h('div', { class: 'name', onclick: () => go('review', { id: x.id, page: x.page }) }, x.name + ' · ' + t('page_of', { a: x.page + 1, b: '…' }).replace('/…', '')),
        h('div', { class: 'meta' }, x.line)), h('div', {}))));
  }
  root.append(h('h1', {}, t('docs_title')), search, list);
  show();
  // a delete button on every row of this page
  list.addEventListener('contextmenu', (e) => e.preventDefault());
  for (const row of list.querySelectorAll('.item')) {
    const i = [...list.children].indexOf(row);
    const d = S.docs[i];
    if (!d) continue;
    row.querySelector('.btns').append(h('button', { class: 'small danger', onclick: async () => {
      if (!confirm(t('confirm_delete', { name: d.name }))) return;
      try { await call('delete_doc', { id: d.id }); await reloadDocs(); go('docs'); } catch (e) { fail(e); }
    } }, t('delete')));
  }
}

// ---------- review ----------
async function renderReview(root, arg) {
  const id = typeof arg === 'object' ? arg.id : arg;
  let pageNo = typeof arg === 'object' ? arg.page || 0 : 0;
  let data;
  try { data = await call('get_doc', { id }); } catch (e) { fail(e); return go('docs'); }
  const { meta, doc } = data;
  // empty lists are left out of the JSON
  for (const p of doc.pages) { p.lines = p.lines || []; for (const l of p.lines) { l.flags = l.flags || []; l.words = l.words || []; } }
  let tab = 'lines';
  const title = h('input', { class: 'title-edit', value: meta.name, onchange: async (e) => {
    try { await call('rename_doc', { id, name: e.target.value }); toast(t('saved')); reloadDocs(); } catch (err) { fail(err); }
  } });
  const viewer = h('div', { class: 'viewer' });
  const side = h('div', {});
  const pager = h('div', { class: 'row' });
  root.append(h('div', { class: 'row' }, h('button', { class: 'small', onclick: () => go('docs') }, t('back')), title),
    h('div', { class: 'meta muted', style: 'margin:0 0 10px' }, [meta.source, t('pages', { n: meta.pages }), meta.unsure ? t('unsure', { n: meta.unsure }) : null, meta.device].filter(Boolean).join(' · ')),
    h('div', { class: 'review' }, h('div', {}, pager, viewer), side),
    h('div', { class: 'exportbar' }, h('strong', { style: 'align-self:center' }, t('export_to')),
      ['pdf', 'docx', 'xlsx', 'md', 'txt'].map((f) => h('button', { class: f === 'pdf' ? 'primary' : '', onclick: () => exportDoc(id, [f]) }, { pdf: 'PDF', docx: 'Word', xlsx: 'Excel', md: 'Markdown', txt: 'TXT' }[f])),
      h('button', { onclick: () => exportDoc(id, ['pdf', 'md', 'docx', 'xlsx', 'txt']) }, t('all5')),
      h('button', { onclick: () => copyDoc(id) }, t('copy')),
      S.info.mobile ? null : h('button', { onclick: () => call('show_in_folder', { path: S.settings.output }).catch(fail) }, t('folder'))));

  async function showPage() {
    const page = doc.pages[pageNo];
    pager.replaceChildren(
      h('button', { class: 'small', disabled: pageNo === 0, onclick: () => { pageNo--; showPage(); } }, '‹'),
      h('span', {}, t('page_of', { a: pageNo + 1, b: doc.pages.length })),
      h('button', { class: 'small', disabled: pageNo >= doc.pages.length - 1, onclick: () => { pageNo++; showPage(); } }, '›'),
      h('button', { class: 'small', onclick: () => copyDoc(id, pageNo) }, t('copy')));
    const img = h('img', { alt: '' });
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', `0 0 ${page.width} ${page.height}`);
    svg.setAttribute('preserveAspectRatio', 'none');
    page.lines.forEach((l, i) => {
      const p = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
      p.setAttribute('points', l.quad.map((q) => q.join(',')).join(' '));
      p.dataset.i = i;
      if (l.flags.includes('low_confidence')) p.classList.add('unsure');
      p.addEventListener('click', () => focusLine(i, true));
      svg.append(p);
    });
    viewer.replaceChildren(img, svg);
    call('page_preview', { id, page: pageNo }).then((src) => { img.src = src; }).catch(fail);
    showSide();
  }

  function focusLine(i, scroll) {
    for (const el of viewer.querySelectorAll('polygon.on')) el.classList.remove('on');
    viewer.querySelector(`polygon[data-i="${i}"]`)?.classList.add('on');
    for (const el of side.querySelectorAll('.line.on')) el.classList.remove('on');
    const row = side.querySelector(`.line[data-i="${i}"]`);
    if (row) { row.classList.add('on'); if (scroll) { row.scrollIntoView({ block: 'center' }); row.querySelector('input').focus(); } }
  }

  function showSide() {
    const page = doc.pages[pageNo];
    const tabs = h('div', { class: 'tabs' }, ['lines', 'text', 'json'].map((k) => h('button', { class: tab === k ? 'on' : '', onclick: () => { tab = k; showSide(); } }, t('tab_' + k))));
    let body;
    if (tab === 'lines') {
      body = h('div', {}, h('div', { class: 'muted', style: 'font-size:.82rem;margin-bottom:6px' }, t('edit_hint')),
        h('div', { class: 'lines' }, page.lines.map((l, i) => {
          const input = h('input', { value: l.text, onfocus: () => focusLine(i), onkeydown: (e) => e.key === 'Enter' && e.target.blur(),
            onchange: async (e) => {
              try {
                await call('edit_line', { id, page: pageNo, line: i, text: e.target.value });
                l.text = e.target.value; l.flags = l.flags.filter((f) => f !== 'low_confidence').concat('edited');
                e.target.parentElement.className = 'line edited on';
                viewer.querySelector(`polygon[data-i="${i}"]`)?.classList.remove('unsure');
                page.text = page.lines.map((x) => x.text).join('\n');
              } catch (err) { fail(err); }
            } });
          const cls = 'line' + (l.flags.includes('low_confidence') ? ' unsure' : '') + (l.flags.includes('edited') ? ' edited' : '');
          return h('div', { class: cls, 'data-i': i }, h('small', {}, l.confidence == null ? '' : Math.round(l.confidence * 100)), input);
        })));
    } else if (tab === 'text') {
      body = h('pre', { class: 'plain' }, page.text);
    } else {
      body = h('pre', { class: 'plain', style: 'font-family:Consolas,monospace;font-size:12px' }, JSON.stringify(page, null, 1));
    }
    side.replaceChildren(tabs, body);
  }
  showPage();
}

// ---------- settings ----------
function renderSettings(root, focus) {
  const s = JSON.parse(JSON.stringify(S.settings));
  const radio = (name, value, label, checked, onchange) => h('label', {}, h('input', { type: 'radio', name, value, checked, onchange }), label);
  const box = (label, checked, onchange) => h('label', {}, h('input', { type: 'checkbox', checked, onchange }), label);
  const out = h('input', { value: s.output, style: 'flex:1;min-width:240px', onchange: (e) => { s.output = e.target.value; } });
  const folders = h('div', { class: 'folders' });
  const drawFolders = () => folders.replaceChildren(...s.hot_folders.map((f, i) => h('div', { class: 'f' }, h('span', {}, f),
    h('button', { class: 'small', onclick: () => call('show_in_folder', { path: f }).catch(fail) }, t('open')),
    h('button', { class: 'small danger', onclick: () => { s.hot_folders.splice(i, 1); drawFolders(); } }, '✕'))));
  drawFolders();
  const brainBox = h('div', { class: 'field' });

  function drawBrain() {
    const b = s.brain;
    const pick = (p) => { b.provider = p; drawBrain(); };
    const parts = [h('div', { class: 'choices', style: 'flex-direction:column;gap:6px' },
      radio('brain', 'off', t('brain_off'), b.provider === 'off', () => pick('off')),
      radio('brain', 'local', t('brain_local'), b.provider === 'local', () => pick('local')),
      radio('brain', 'chatgpt', t('brain_chatgpt'), b.provider === 'chatgpt', () => pick('chatgpt')))];
    const modelSel = (current) => h('select', { onchange: (e) => { if (b.provider === 'local') b.local_model = e.target.value; else b.chatgpt_model = e.target.value; } },
      h('option', { value: '' }, t('auto_model')), current ? h('option', { value: current, selected: true }, current) : null);
    async function loadModels(sel) {
      try {
        const list = await call('brain_models', { brain: b });
        const cur = b.provider === 'local' ? b.local_model : b.chatgpt_model;
        sel.replaceChildren(h('option', { value: '' }, t('auto_model')), ...list.map((m) => h('option', { value: m, selected: m === cur }, m)));
      } catch (e) { fail(e); }
    }
    if (b.provider === 'local') {
      const sel = modelSel(b.local_model);
      parts.push(h('div', { class: 'row' }, h('span', {}, t('local_url')), h('input', { value: b.local_url, style: 'flex:1', onchange: (e) => { b.local_url = e.target.value; } })),
        h('div', { class: 'row' }, h('span', {}, t('model')), sel, h('button', { class: 'small', onclick: () => loadModels(sel) }, t('refresh'))));
    }
    if (b.provider === 'chatgpt') {
      const info = S.info.chatgpt;
      const status = h('div', {});
      if (info.signed_in) {
        const who = info.identity ? info.identity.filter(Boolean).join(' · ') : '';
        const sel = modelSel(b.chatgpt_model);
        status.append(h('div', { class: 'row' }, h('strong', {}, t('connected', { who })),
          h('button', { class: 'small', onclick: async () => { await call('chatgpt_logout').catch(fail); await refresh(); drawBrain(); } }, t('disconnect'))),
          h('div', { class: 'row' }, h('span', {}, t('model')), sel, h('button', { class: 'small', onclick: () => loadModels(sel) }, t('refresh')),
            h('span', {}, t('effort')), h('select', { onchange: (e) => { b.effort = e.target.value; } }, ['low', 'medium', 'high'].map((x) => h('option', { value: x, selected: b.effort === x }, x)))));
      } else {
        const code = h('div', {});
        status.append(h('button', { class: 'primary', onclick: async (e) => {
          e.target.disabled = true;
          code.replaceChildren(h('span', { class: 'muted' }, t('waiting_code')), h('button', { class: 'small', onclick: () => call('chatgpt_cancel') }, t('cancel')));
          const un = await T.event.listen('chatgpt_code', (ev) => code.replaceChildren(h('p', {}, t('code_help', { url: ev.payload.url })), h('div', { class: 'code-box' }, ev.payload.code),
            h('button', { class: 'small', onclick: () => call('chatgpt_cancel') }, t('cancel'))));
          try { await call('chatgpt_login'); await refresh(); toast(t('saved')); } catch (err) { fail(err); }
          un(); drawBrain();
        } }, t('connect')), code);
      }
      parts.push(status);
    }
    brainBox.replaceChildren(h('div', { class: 'label', id: 'brain' }, t('set_brain')), ...parts);
  }
  drawBrain();

  const gpu = S.info.gpu_built;
  root.append(h('h1', {}, t('set_title')), h('div', { class: 'settings' },
    h('div', { class: 'card field' }, h('div', { class: 'label' }, t('set_mode')), h('div', { class: 'choices' },
      radio('mode', 'cpu', t('mode_cpu'), s.mode === 'cpu', () => { s.mode = 'cpu'; }),
      gpu ? radio('mode', 'gpu', t('mode_gpu'), s.mode === 'gpu', () => { s.mode = 'gpu'; }) : h('span', { class: 'muted' }, t('mode_gpu_none')))),
    packsCard(),
    h('div', { class: 'card field' }, h('div', { class: 'label' }, t('set_formats')),
      h('div', { class: 'choices' }, ['pdf', 'docx', 'xlsx', 'md', 'txt'].map((f) => box({ pdf: 'PDF', docx: 'Word (.docx)', xlsx: 'Excel (.xlsx)', md: 'Markdown', txt: 'TXT' }[f], s.formats.includes(f),
        (e) => { s.formats = s.formats.filter((x) => x !== f).concat(e.target.checked ? [f] : []); }))),
      box(t('set_auto'), s.auto_export, (e) => { s.auto_export = e.target.checked; }),
      box(t('set_merge'), s.merge_drops, (e) => { s.merge_drops = e.target.checked; })),
    h('div', { class: 'card field' }, h('div', { class: 'label' }, t('set_output')),
      h('div', { class: 'row' }, out, S.info.mobile ? null : [h('button', { onclick: async () => { const f = await call('pick_folder'); if (f) { s.output = f; out.value = f; } } }, t('choose')),
        h('button', { onclick: () => call('show_in_folder', { path: s.output }).catch(fail) }, t('open'))])),
    S.info.mobile ? null : h('div', { class: 'card field', id: 'hot' }, h('div', { class: 'label' }, t('set_hot')), h('div', { class: 'muted' }, t('hot_help')), folders,
      h('div', {}, h('button', { onclick: async () => { const f = await call('pick_folder'); if (f && !s.hot_folders.includes(f)) { s.hot_folders.push(f); drawFolders(); } } }, t('add_folder')))),
    h('div', { class: 'card' }, brainBox),
    skillsCard(),
    h('div', { class: 'card field' }, h('div', { class: 'label' }, t('set_keep')),
      h('input', { type: 'number', min: 0, max: 3650, value: s.keep_days, style: 'width:120px', onchange: (e) => { s.keep_days = Math.max(0, parseInt(e.target.value, 10) || 0); } })),
    h('div', { class: 'row' }, h('button', { class: 'primary', onclick: async () => {
      try { await saveSettings(Object.assign(s, { doc_lang: S.settings.doc_lang })); toast(t('saved')); await refresh(); updateGodoHead(); } catch (e) { /* shown */ }
    } }, t('save'))),
    h('div', { class: 'card about' }, h('h3', {}, t('about')),
      h('p', {}, `INGODOCR ${S.info.version} · ${S.info.gpu_built ? 'CPU + GPU (DirectML)' : 'CPU'}`),
      h('p', {}, S.info.credit), (S.info.packs || []).filter((p) => p.installed && p.lang !== 'th').map((p) => h('p', {}, p.credit)),
      h('p', {}, 'PDFium (BSD-3-Clause / Apache-2.0) · ONNX Runtime (MIT) · Anuphan, Mali (OFL)'),
      h('p', {}, t('license')), h('p', { class: 'muted' }, t('data_folder') + ': ' + S.info.data))));
  if (focus) setTimeout(() => document.getElementById(focus)?.scrollIntoView({ block: 'start', behavior: 'smooth' }), 30);
}

// ---------- GODO's skills (as INGODVDO) ----------
function skillsCard() {
  const card = h('div', { class: 'card field', id: 'skills' });
  const installed = (name) => { toast(t('skill_installed', { name })); draw(); };
  async function draw() {
    let list = [];
    try { list = await call('skills_list'); } catch (e) { fail(e); }
    const fileInput = h('input', { type: 'file', accept: '.skill,.zip', hidden: true, onchange: async (e) => {
      const f = e.target.files[0];
      if (!f) return;
      const data = btoa(Array.from(new Uint8Array(await f.arrayBuffer()), (b) => String.fromCharCode(b)).join(''));
      try { installed(await call('skill_install_bytes', { data })); } catch (err) { fail(err); }
    } });
    const pick = (folder) => async () => {
      if (S.info.mobile) { fileInput.click(); return; }
      try { const name = await call('skill_pick', { folder }); if (name) installed(name); } catch (e) { fail(e); }
    };
    card.replaceChildren(...[
      h('div', { class: 'label' }, t('skills')),
      h('div', { class: 'muted' }, t('skills_help')),
      list.length ? list.map((s) => h('div', { class: 'skill-row' },
        h('div', { style: 'flex:1;min-width:0' }, h('strong', {}, s.name), s.default ? h('span', { class: 'muted' }, ' · ' + t('skill_default')) : null,
          h('div', { class: 'muted', style: 'font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap', title: s.description }, s.description)),
        h('button', { class: 'small danger', onclick: async () => {
          if (!confirm(t('confirm_uninstall_skill', { name: s.name }))) return;
          try { await call('skill_uninstall', { name: s.name }); draw(); } catch (e) { fail(e); }
        } }, t('skill_uninstall')))) : h('p', { class: 'muted' }, t('skills_none')),
      h('div', { class: 'row' },
        h('button', { onclick: pick(false) }, t('skill_file')),
        S.info.mobile ? null : h('button', { onclick: pick(true) }, t('skill_folder')),
        list.some((s) => s.default) ? null : h('button', { onclick: async () => { try { await call('skills_defaults'); draw(); } catch (e) { fail(e); } } }, t('skills_defaults')),
        fileInput)].flat());
  }
  draw();
  return card;
}
