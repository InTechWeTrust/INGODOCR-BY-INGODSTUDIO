// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// GODO's panel, as in INGODVDO: messages, every step it took (click to see the result), Allow / Don't allow.
'use strict';
const G = { session: null, busy: false };

function updateGodoHead() {
  const b = S.settings.brain;
  const name = b.provider === 'off' ? t('godo_brain_off') : b.provider === 'local' ? 'Local · ' + (b.local_model || t('auto_model')) : 'ChatGPT · ' + (b.chatgpt_model || t('auto_model'));
  $('#godo-brain').textContent = name;
  $('#godo-privacy').hidden = b.provider !== 'chatgpt';
}

function godoWelcome() {
  const lines = $('#godo-lines');
  lines.replaceChildren(h('div', { class: 'godo-welcome' }, h('img', { src: 'godo.png', alt: '' }), h('p', {}, t('godo_hello')),
    ['ex1', 'ex2', 'ex3'].map((k) => h('button', { class: 'godo-example', onclick: () => godoSend(t(k)) }, t(k)))));
}

function godoAdd(el) {
  const lines = $('#godo-lines');
  lines.querySelector('.godo-welcome')?.remove();
  lines.append(el);
  lines.scrollTop = lines.scrollHeight;
  return el;
}

function godoShow(out) {
  for (const s of out.steps) {
    if (s.kind === 'say') godoAdd(h('div', { class: 'godo-msg bot' }, s.text));
    else if (s.kind === 'tool') godoAdd(h('details', { class: 'godo-step' }, h('summary', {}, s.text)));
    else if (s.kind === 'result') {
      const last = [...document.querySelectorAll('#godo-lines details.godo-step')].pop();
      if (last && !last.querySelector('pre')) { last.append(h('pre', {}, s.text)); if (s.ok === false) last.classList.add('failed'); }
      else godoAdd(h('details', { class: 'godo-step' + (s.ok === false ? ' failed' : '') }, h('summary', {}, '…'), h('pre', {}, s.text)));
    } else if (s.kind === 'error') godoAdd(h('div', { class: 'godo-msg bot bad' }, s.text));
  }
  if (out.outcome === 'approval') {
    $('#godo-ask').textContent = t('ask_allow') + '\n' + out.reply;
    $('#godo-approval').hidden = false;
  } else if (out.reply && out.outcome !== 'brain_trouble') {
    godoAdd(h('div', { class: 'godo-msg bot' }, out.reply));
  }
  G.session = out.session;
}

async function godoRun(fn) {
  G.busy = true;
  const dots = godoAdd(h('div', { class: 'dots' }, h('i'), h('i'), h('i')));
  try { godoShow(await fn()); } catch (e) { godoAdd(h('div', { class: 'godo-msg bot bad' }, String(e))); }
  dots.remove();
  G.busy = false;
}

function godoSend(text) {
  text = (text || '').trim();
  if (!text || G.busy) return;
  $('#godo-approval').hidden = true;
  godoAdd(h('div', { class: 'godo-msg me' }, text));
  $('#godo-text').value = '';
  return godoRun(() => call('godo_send', { session: G.session, text, autopilot: $('#godo-auto').checked }));
}

function godoAnswer(yes) {
  $('#godo-approval').hidden = true;
  if (!G.session) return;
  return godoRun(() => call('godo_approve', { session: G.session, yes }));
}

function initGodo() {
  const panel = $('#godo');
  const open = () => { panel.classList.add('open'); updateGodoHead(); $('#godo-text').focus(); };
  $('#godo-fab').onclick = () => (panel.classList.contains('open') ? panel.classList.remove('open') : open());
  $('#nav-godo').onclick = open;
  $('#godo-close').onclick = () => panel.classList.remove('open');
  $('#godo-new').onclick = () => { G.session = null; $('#godo-approval').hidden = true; godoWelcome(); };
  $('#godo-form').onsubmit = (e) => { e.preventDefault(); godoSend($('#godo-text').value); };
  $('#godo-text').onkeydown = (e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); godoSend(e.target.value); } };
  $('#godo-yes').onclick = () => godoAnswer(true);
  $('#godo-no').onclick = () => godoAnswer(false);
  updateGodoHead();
  godoWelcome();
}
