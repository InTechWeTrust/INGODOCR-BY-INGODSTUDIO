// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// GODO's panel, as in INGODVDO: messages and every step as it happens (click a step to see its result),
// Allow / Don't allow, Stop, the ☰ list of earlier chats, ＋ new chat, and GODO's own brain under the header.
'use strict';
const G = { session: null, busy: false, gpt: [] };

/// The brain GODO uses now: its own choice, or Settings → GODO's brain.
function godoBrain() {
  const b = Object.assign({}, S.settings.brain);
  const own = S.settings.godo_brain || { source: 'settings' };
  if (own.source === 'off' || own.source === 'local') b.provider = own.source;
  if (own.source === 'chatgpt') { b.provider = 'chatgpt'; if (own.model) b.chatgpt_model = own.model; if (own.effort) b.effort = own.effort; }
  return b;
}

function updateGodoHead() {
  const b = godoBrain();
  const name = b.provider === 'off' ? t('godo_brain_off')
    : b.provider === 'local' ? 'Local · ' + (b.local_model || t('auto_model'))
    : 'GPT · ' + (b.chatgpt_model || t('auto_model')) + ' · ' + b.effort + (S.info?.chatgpt?.signed_in ? '' : ' · ' + t('not_connected'));
  $('#godo-brain').textContent = name;
  $('#godo-privacy').hidden = b.provider !== 'chatgpt';
  $('#godo-chats').title = t('godo_chats');
  $('#godo-new').title = t('godo_new');
  drawBrainBar();
}

/// The list under the header: As in Settings, No brain, This PC, then every GPT model with its effort.
function drawBrainBar() {
  const own = S.settings.godo_brain || { source: 'settings' };
  const current = own.source === 'chatgpt' ? 'gpt:' + (own.model || S.settings.brain.chatgpt_model) : own.source;
  const models = [...new Set([S.settings.brain.chatgpt_model, 'gpt-6-luna', ...G.gpt].filter(Boolean))];
  const save = (patch) => saveSettings({ godo_brain: Object.assign({}, own, patch) }).then(updateGodoHead).catch(fail);
  const sel = h('select', { title: t('godo_brain'), onchange: (e) => {
    const v = e.target.value;
    if (v.startsWith('gpt:')) save({ source: 'chatgpt', model: v.slice(4), effort: own.effort || S.settings.brain.effort });
    else save({ source: v, model: '', effort: '' });
  } },
  h('option', { value: 'settings', selected: current === 'settings' }, t('as_settings')),
  h('option', { value: 'off', selected: current === 'off' }, t('godo_brain_off')),
  h('option', { value: 'local', selected: current === 'local' }, t('this_pc')),
  models.map((m) => h('option', { value: 'gpt:' + m, selected: current === 'gpt:' + m }, 'GPT · ' + m)));
  const parts = [h('span', { class: 'muted' }, t('brain')), sel];
  if (own.source === 'chatgpt') {
    parts.push(h('select', { class: 'effort', title: t('effort'), onchange: (e) => save({ effort: e.target.value }) },
      ['low', 'medium', 'high'].map((x) => h('option', { value: x, selected: (own.effort || S.settings.brain.effort) === x }, x))));
  }
  $('#godo-brainbar').replaceChildren(...parts);
}

async function loadGptModels() {
  if (!S.info?.chatgpt?.signed_in) return;
  try {
    G.gpt = await call('brain_models', { brain: Object.assign({}, S.settings.brain, { provider: 'chatgpt' }) });
    drawBrainBar();
  } catch (_) { /* offline: keep the short list */ }
}

function godoWelcome() {
  const lines = $('#godo-lines');
  lines.replaceChildren(h('div', { class: 'godo-welcome' }, h('img', { src: 'godo.png', alt: '' }), h('p', {}, t('godo_hello')),
    ['ex1', 'ex2', 'ex3'].map((k) => h('button', { class: 'godo-example', onclick: () => godoSend(t(k)) }, t(k)))));
}

function godoAdd(el) {
  const lines = $('#godo-lines');
  lines.querySelector('.godo-welcome')?.remove();
  const dots = lines.querySelector('.dots');
  if (dots) lines.insertBefore(el, dots); else lines.append(el);
  lines.scrollTop = lines.scrollHeight;
  return el;
}

/// One line of the chat: me, say, tool, result, error or reply.
function godoLine(s) {
  if (s.kind === 'me') godoAdd(h('div', { class: 'godo-msg me' }, s.text));
  else if (s.kind === 'say' || s.kind === 'reply') godoAdd(h('div', { class: 'godo-msg bot' }, s.text));
  else if (s.kind === 'tool') godoAdd(h('details', { class: 'godo-step' }, h('summary', {}, s.text)));
  else if (s.kind === 'result') {
    const last = [...document.querySelectorAll('#godo-lines details.godo-step')].pop();
    if (last && !last.querySelector('pre')) { last.append(h('pre', {}, s.text)); if (s.ok === false) last.classList.add('failed'); }
    else godoAdd(h('details', { class: 'godo-step' + (s.ok === false ? ' failed' : '') }, h('summary', {}, '…'), h('pre', {}, s.text)));
  } else if (s.kind === 'error') godoAdd(h('div', { class: 'godo-msg bot bad' }, s.text));
}

function godoAsk(text) {
  $('#godo-ask').textContent = t('ask_allow') + '\n' + text;
  $('#godo-approval').hidden = false;
}

function godoBusy(on) {
  G.busy = on;
  $('#godo-stop').hidden = !on;
  $('#godo-send').disabled = on;
}

async function godoRun(fn) {
  godoBusy(true);
  G.live = true;
  const lines = $('#godo-lines');
  lines.append(h('div', { class: 'dots' }, h('i'), h('i'), h('i')));
  lines.scrollTop = lines.scrollHeight;
  try {
    const out = await fn();
    G.session = out.session;
    // Lines came as events while GODO worked; a reply that asks first is shown in the Allow box.
    if (out.outcome === 'approval') godoAsk(out.reply);
  } catch (e) { godoAdd(h('div', { class: 'godo-msg bot bad' }, String(e))); }
  G.live = false;
  lines.querySelector('.dots')?.remove();
  godoBusy(false);
}

function godoSend(text) {
  text = (text || '').trim();
  if (!text || G.busy) return;
  closeChats();
  $('#godo-approval').hidden = true;
  $('#godo-text').value = '';
  godoLine({ kind: 'me', text });
  return godoRun(() => call('godo_send', { session: G.session, text, autopilot: $('#godo-auto').checked }));
}

function godoAnswer(yes) {
  $('#godo-approval').hidden = true;
  if (!G.session) return;
  return godoRun(() => call('godo_approve', { session: G.session, yes }));
}

function closeChats() {
  $('#godo-chatlist').hidden = true;
  $('#godo-lines').hidden = false;
}

async function godoOpen(id) {
  try {
    const c = await call('godo_open', { id });
    G.session = c.id;
    closeChats();
    $('#godo-lines').replaceChildren();
    $('#godo-approval').hidden = true;
    for (const l of c.lines) godoLine(l);
    $('#godo-auto').checked = !!c.autopilot;
    if (c.pending) godoAsk(t('ask_pending'));
  } catch (e) { fail(e); }
}

async function showChats() {
  const box = $('#godo-chatlist');
  if (!box.hidden) { closeChats(); return; }
  const draw = (list) => box.replaceChildren(...[
    h('div', { class: 'label' }, t('godo_chats')),
    list.length ? list.map((c) => h('div', { class: 'godo-chat' + (c.id === G.session ? ' on' : ''), onclick: () => godoOpen(c.id) },
      h('span', { class: 't' }, c.title || '…'),
      h('small', {}, new Date(c.updated * 1000).toLocaleString()),
      h('button', { class: 'small danger', title: t('delete'), onclick: async (e) => {
        e.stopPropagation();
        if (!confirm(t('confirm_delete_chat', { name: c.title }))) return;
        try {
          draw(await call('godo_delete', { id: c.id }));
          if (c.id === G.session) { G.session = null; godoWelcome(); }
        } catch (err) { fail(err); }
      } }, '✕'))) : h('p', { class: 'muted' }, t('godo_no_chats'))].flat());
  try { draw(await call('godo_sessions')); } catch (e) { fail(e); return; }
  box.hidden = false;
  $('#godo-lines').hidden = true;
}

function initGodo() {
  const panel = $('#godo');
  const open = () => { panel.classList.add('open'); updateGodoHead(); loadGptModels(); $('#godo-text').focus(); };
  $('#godo-fab').onclick = () => (panel.classList.contains('open') ? panel.classList.remove('open') : open());
  $('#nav-godo').onclick = open;
  $('#godo-close').onclick = () => panel.classList.remove('open');
  $('#godo-new').onclick = () => { if (G.busy) return; G.session = null; closeChats(); $('#godo-approval').hidden = true; godoWelcome(); };
  $('#godo-chats').onclick = () => { if (!G.busy) showChats(); };
  $('#godo-stop').onclick = () => call('godo_stop').catch(fail);
  $('#godo-form').onsubmit = (e) => { e.preventDefault(); godoSend($('#godo-text').value); };
  $('#godo-text').onkeydown = (e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); godoSend(e.target.value); } };
  $('#godo-yes').onclick = () => godoAnswer(true);
  $('#godo-no').onclick = () => godoAnswer(false);
  T.event.listen('godo', (e) => {
    const p = e.payload;
    if (G.live && (!G.session || G.session === p.session)) { G.session = p.session; godoLine(p.line); }
  });
  updateGodoHead();
  godoWelcome();
}

