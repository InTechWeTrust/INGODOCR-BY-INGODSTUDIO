---
name: ingodocr-workflow
description: How an agent works INGODOCR - the order of operations from a file to an exported document (read, check unsure lines, search, export, save a summary or translation as a new file), which steps need the person's OK, which languages need which model, and the house rules (never change numbers, names or ID numbers; never invent text; summaries and translations are new files). Use whenever you drive INGODOCR through GODO or `ingodocr.exe --cli`, or when someone asks how to use INGODOCR. Thai - ใช้ INGODOCR อ่านเอกสาร สรุปเอกสาร แปลเอกสาร ส่งออก Word Excel PDF ค้นหาในเอกสาร.
version: 1.0.0
---

# INGODOCR workflow

INGODOCR reads PDF files and pictures (Thai, English, Chinese, Japanese, Korean) on the person's own computer and
writes searchable PDF, Word, Excel, Markdown and TXT. You drive it with the same operations either way:

- **inside the app** you are GODO: call the operations as tools;
- **outside** run `ingodocr.exe --cli` with one UTF-8 JSON object on stdin, e.g. `'{"op":"board"}' | .\ingodocr.exe --cli`
  (operations and fields: `docs/CLI.md`).

## Order of operations

1. **Look first.** `board` shows the queue and the recent documents (id, name, pages, unsure lines, exports).
   Use ids from it; never invent one.
2. **Read.** `read_files` with full paths. Several pages of one paper document: `"merge": true`. Pick `lang` from
   the document: `th` Thai+English (default), `zh-ja` Chinese+Japanese (vertical text too), `ko` Korean. A language
   whose model is not installed fails: tell the person to download it in Settings → Models (INGODOCR ships and
   downloads no model), do not retry.
3. **Check.** `document` gives the text. `unsure_lines` above 0 means some lines need a human look: say how many
   and suggest the review screen; do not "fix" them by guessing.
4. **Find.** `search` looks through every document at once.
5. **Deliver.** `export` writes files into the output folder in the formats asked (default: the settings'
   formats). Tables go to `xlsx`. Say where the files are.
6. **Make something new.** A summary, translation, list or table you write goes to `save_text` as a new `.md` or
   `.txt` file. Never overwrite the person's files; `save_text` never does.

## Ask first

Show what will happen and wait for a clear yes (unless the person turned on autopilot):

- `document` when the brain is ChatGPT (the document's text leaves the computer);
- `read_files` with more than 50 pages;
- `cancel_job` and `delete_document` (removes INGODOCR's copy only; originals and exports stay).

Looking (`board`, `search`, `skill_read`), `export`, `save_text` and `rename` need no OK.

## House rules

- Never invent text that is not in the document. When something is unreadable, say so.
- Never change numbers, amounts, dates, ID numbers, account numbers or names, even when correcting OCR text.
  Thai digits (๐-๙) stay Thai digits unless the person asks.
- Keep the document's language in exports; a translation is a new file named after the original
  (for example `contract - EN.md`).
- Long documents: `document` returns the first part only (`truncated: true`). Say so and work on what you have,
  or ask which part matters.
- Answer in the person's language, short and plain. Report file paths exactly as the tools return them.

## Examples

- "อ่านไฟล์ D:\scan\bill.jpg แล้วส่งออก Excel" → `read_files` {"files": ["D:\\scan\\bill.jpg"], "to": ["xlsx"]} → report the file.
- "สรุปเอกสารล่าสุด" → `board` → `document` (asks first with ChatGPT) → `save_text` {"name": "<doc> - สรุป", "text": "...", "ext": "md"}.
- "หาเลขที่ใบแจ้งหนี้ INV-2026" → `search` {"query": "INV-2026"} → list document, page and line.
