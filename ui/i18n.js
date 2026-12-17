// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// Screen words in Thai and English. t(key, {name}) fills {name}.
'use strict';
const WORDS = {
  th: {
    tagline: 'อ่านเอกสารในเครื่อง', nav_home: 'หน้าแรก', nav_docs: 'เอกสาร', nav_settings: 'ตั้งค่า',
    engine_ready: 'พร้อม · {device}', engine_missing: 'ไม่พบโมเดล', cpu: 'CPU ปกติ', gpu: 'GPU เร็ว',
    home_title: 'อ่านเอกสาร', drop_big: 'ลากไฟล์ PDF รูป หรือโฟลเดอร์ มาวางตรงนี้', drop_small: 'หรือคลิกเพื่อเลือกไฟล์ · Ctrl+V วางรูปจากคลิปบอร์ด',
    open_files: '📂 เปิดไฟล์', phone: '📱 ถ่ายจากมือถือ', hot_folder: '🖨 โฟลเดอร์รับสแกน', paste: '📋 วางรูป (Ctrl+V)',
    queue: 'คิวงาน', recent: 'ล่าสุด', no_jobs: 'ยังไม่มีงาน', no_docs: 'ยังไม่มีเอกสาร ลองลากไฟล์มาวางด้านบน',
    st_waiting: 'รอ', st_reading: 'กำลังอ่าน', st_done: 'เสร็จ', st_failed: 'ไม่สำเร็จ', st_cancelled: 'ยกเลิก',
    cancel: 'ยกเลิก', view: 'ดู/แก้', copy: 'คัดลอก', folder: 'โฟลเดอร์', delete: 'ลบ', open: 'เปิด',
    pages: '{n} หน้า', unsure: 'ไม่มั่นใจ {n} บรรทัด', seconds: '{s} วิ',
    docs_title: 'เอกสารทั้งหมด', search: 'ค้นข้อความในทุกเอกสาร…', hits: 'พบ {n} บรรทัด',
    confirm_delete: 'ลบ "{name}" ออกจาก INGODOCR? (ไฟล์ต้นฉบับและไฟล์ที่ส่งออกแล้วยังอยู่)',
    back: '← กลับ', page_of: 'หน้า {a}/{b}', tab_lines: 'บรรทัด (แก้ได้)', tab_text: 'ข้อความ', tab_json: 'JSON',
    saved: 'บันทึกแล้ว', exported: 'ส่งออกแล้ว {n} ไฟล์', copied: 'คัดลอกแล้ว วางใน Word หรือ Excel ได้เลย', export_to: 'ส่งออก:',
    all5: 'ครบ 5 แบบ', edit_hint: 'แก้ข้อความในช่องแล้วกด Enter หรือคลิกที่อื่น · สีเหลือง = เครื่องไม่มั่นใจ',
    set_title: 'ตั้งค่า', set_lang: 'ภาษาหน้าจอ', set_mode: 'โหมด', mode_cpu: 'ปกติ (CPU) ใช้ได้ทุกเครื่อง', mode_gpu: 'เร็ว (GPU)',
    mode_gpu_none: 'รุ่นนี้ไม่มีโหมด GPU', set_formats: 'รูปแบบส่งออก', set_auto: 'ส่งออกให้เองทันทีที่อ่านเสร็จ',
    set_output: 'โฟลเดอร์ผลลัพธ์', choose: 'เลือก…', set_merge: 'วางหลายไฟล์พร้อมกัน = รวมเป็นเอกสารเดียว (สแกนรัวทีละหน้า)',
    set_hot: 'โฟลเดอร์รับสแกน (เครื่องถ่ายเอกสาร / สแกนเนอร์)', hot_help: 'ตั้งเครื่องถ่ายเอกสารให้ "Scan to Folder" มาที่โฟลเดอร์นี้ ไฟล์ใหม่จะถูกอ่านเองแล้วย้ายไปโฟลเดอร์ done',
    add_folder: '+ เพิ่มโฟลเดอร์', set_keep: 'เก็บเอกสารในแอปกี่วัน (0 = เก็บตลอด)', set_brain: 'สมองของ GODO',
    brain_off: 'ไม่ใช้สมอง (OCR ใช้ได้ครบ)', brain_local: 'ในเครื่อง (LM Studio, llama.cpp, Ollama…)', brain_chatgpt: 'บัญชี ChatGPT ของคุณ',
    local_url: 'ที่อยู่เซิร์ฟเวอร์', model: 'โมเดล', auto_model: '(อัตโนมัติ)', refresh: 'โหลดรายการ', effort: 'ระดับการคิด',
    connect: 'เชื่อมบัญชี ChatGPT', disconnect: 'ยกเลิกการเชื่อม', connected: 'เชื่อมแล้ว: {who}',
    code_help: 'เปิดหน้าเว็บที่เด้งขึ้น (หรือ {url}) ลงชื่อเข้า ChatGPT แล้วใส่รหัสนี้:', waiting_code: 'รอคุณใส่รหัส…',
    save: 'บันทึก', about: 'เกี่ยวกับ', data_folder: 'โฟลเดอร์ข้อมูล', license: 'ไลเซนส์ BUSL-1.1 (ใช้ฟรีสำหรับบุคคลและองค์กรรายได้ไม่ถึง 100,000 ดอลลาร์ต่อปี) ดูไฟล์ LICENSE',
    phone_title: 'ถ่ายจากมือถือ', phone_help: 'ให้มือถืออยู่ใน Wi-Fi เดียวกับคอม แล้วสแกน QR นี้ด้วยกล้อง ถ่ายทีละหน้า แล้วกด "ส่งให้อ่าน"',
    phone_got: 'ได้รับ {n} หน้า', phone_stop: 'ปิดการเชื่อมมือถือ', close: 'ปิด',
    notice_local: 'พบสมองในเครื่องที่ {url} ให้ GODO ใช้ตัวนี้ไหม? (ข้อความไม่ออกนอกเครื่อง)',
    notice_none: 'GODO ช่วยสรุป แปล ดึงข้อมูลลง Excel ได้ ถ้าเลือกสมอง: ในเครื่อง หรือบัญชี ChatGPT ของคุณ',
    use_local: 'ใช้สมองในเครื่อง', use_chatgpt: 'ใช้ ChatGPT', go_settings: 'ไปที่ตั้งค่า',
    gpu_fallback: 'เปิด GPU ไม่ได้ จึงอ่านด้วย CPU แทน', godo_new: 'แชตใหม่', allow: 'อนุญาต', deny: 'ไม่อนุญาต',
    autopilot: 'ทำต่อเองไม่ต้องถาม', send: 'ส่ง', godo_privacy: 'สมองเป็น ChatGPT: ข้อความที่คุยและเอกสารที่อนุญาตจะส่งไป OpenAI',
    godo_hello: 'สวัสดี ผมโกโด สั่งงานเป็นภาษาไทยหรืออังกฤษได้เลย', godo_brain_off: 'ไม่มีสมอง (คำสั่งง่าย ๆ)',
    ex1: 'สรุปเอกสารล่าสุดให้หน่อย', ex2: 'ส่งออกเอกสารล่าสุดเป็น Excel', ex3: 'มีเอกสารอะไรบ้าง', ask_allow: 'GODO ขออนุญาต:',
    no_pack: 'ไม่พบโมเดลภาษาไทย/อังกฤษ ลองติดตั้งใหม่', no_pdf: 'ไม่พบ PDFium อ่าน PDF ไม่ได้ ลองติดตั้งใหม่',
  },
  en: {
    tagline: 'Read documents on your computer', nav_home: 'Home', nav_docs: 'Documents', nav_settings: 'Settings',
    engine_ready: 'Ready · {device}', engine_missing: 'Model missing', cpu: 'CPU normal', gpu: 'GPU fast',
    home_title: 'Read documents', drop_big: 'Drop PDF files, pictures or folders here', drop_small: 'or click to choose files · Ctrl+V pastes a picture',
    open_files: '📂 Open files', phone: '📱 From a phone', hot_folder: '🖨 Scan folder', paste: '📋 Paste (Ctrl+V)',
    queue: 'Queue', recent: 'Recent', no_jobs: 'No jobs yet', no_docs: 'No documents yet. Drop a file above.',
    st_waiting: 'Waiting', st_reading: 'Reading', st_done: 'Done', st_failed: 'Failed', st_cancelled: 'Cancelled',
    cancel: 'Cancel', view: 'View/edit', copy: 'Copy', folder: 'Folder', delete: 'Delete', open: 'Open',
    pages: '{n} pages', unsure: '{n} unsure lines', seconds: '{s} s',
    docs_title: 'All documents', search: 'Search text in every document…', hits: '{n} lines found',
    confirm_delete: 'Remove "{name}" from INGODOCR? (The original and exported files stay.)',
    back: '← Back', page_of: 'Page {a}/{b}', tab_lines: 'Lines (editable)', tab_text: 'Text', tab_json: 'JSON',
    saved: 'Saved', exported: 'Exported {n} files', copied: 'Copied. Paste into Word or Excel.', export_to: 'Export:',
    all5: 'All 5', edit_hint: 'Edit a line, then press Enter or click elsewhere · yellow = the engine was unsure',
    set_title: 'Settings', set_lang: 'Screen language', set_mode: 'Mode', mode_cpu: 'Normal (CPU), any computer', mode_gpu: 'Fast (GPU)',
    mode_gpu_none: 'This build has no GPU mode', set_formats: 'Export formats', set_auto: 'Export as soon as a document is read',
    set_output: 'Output folder', choose: 'Choose…', set_merge: 'Several files dropped together = one document (page-by-page scans)',
    set_hot: 'Scan folders (copiers / scanners)', hot_help: 'Set the copier to "Scan to Folder" into this folder. New files are read and moved to its done folder.',
    add_folder: '+ Add folder', set_keep: 'Days to keep documents in the app (0 = forever)', set_brain: "GODO's brain",
    brain_off: 'No brain (OCR works fully)', brain_local: 'On this computer (LM Studio, llama.cpp, Ollama…)', brain_chatgpt: 'Your ChatGPT account',
    local_url: 'Server address', model: 'Model', auto_model: '(automatic)', refresh: 'Load list', effort: 'Thinking effort',
    connect: 'Connect ChatGPT', disconnect: 'Disconnect', connected: 'Connected: {who}',
    code_help: 'Open the page that appeared (or {url}), sign in to ChatGPT and enter this code:', waiting_code: 'Waiting for the code…',
    save: 'Save', about: 'About', data_folder: 'Data folder', license: 'License BUSL-1.1 (free for individuals and organisations under USD 100,000 a year). See LICENSE.',
    phone_title: 'From a phone', phone_help: 'Put the phone on the same Wi-Fi, scan this QR code with its camera, take the pages, then tap "Read them".',
    phone_got: '{n} pages received', phone_stop: 'Stop phone link', close: 'Close',
    notice_local: 'A local brain answers at {url}. Let GODO use it? (Nothing leaves this computer.)',
    notice_none: 'GODO can summarise, translate and pull data into Excel with a brain: on this computer or your ChatGPT account.',
    use_local: 'Use the local brain', use_chatgpt: 'Use ChatGPT', go_settings: 'Open Settings',
    gpu_fallback: 'The GPU could not start; reading on the CPU instead', godo_new: 'New chat', allow: 'Allow', deny: "Don't allow",
    autopilot: 'Go on without asking', send: 'Send', godo_privacy: 'The brain is ChatGPT: the chat and documents you allow are sent to OpenAI',
    godo_hello: "Hi, I'm GODO. Tell me what to do in Thai or English.", godo_brain_off: 'No brain (plain commands)',
    ex1: 'Summarise the latest document', ex2: 'Export the latest document to Excel', ex3: 'Which documents do I have?', ask_allow: 'GODO asks to:',
    no_pack: 'The Thai/English model is missing; reinstall', no_pdf: 'PDFium is missing, PDF files cannot be read; reinstall',
  },
};

let LANG = 'th';
function t(key, vars) {
  let s = (WORDS[LANG] && WORDS[LANG][key]) || WORDS.en[key] || key;
  for (const [k, v] of Object.entries(vars || {})) s = s.split('{' + k + '}').join(v);
  return s;
}
function applyWords(root) {
  document.documentElement.lang = LANG;
  for (const el of (root || document).querySelectorAll('[data-t]')) el.textContent = t(el.dataset.t);
}
