# INGODOCR manual

> Version 0.1.0 · **[คู่มือภาษาไทย → MANUAL.md](MANUAL.md)**

## 1. Install

1. Double-click `INGODOCR_0.1.0_x64-setup.exe` and click through (per-user, no administrator rights).
2. Open **INGODOCR** from Start. It works at once; the Thai/English model comes with the installer.

## 2. Read documents

| Way | How |
| --- | --- |
| Drag and drop | Drop PDF files, pictures or whole folders on the window |
| Open files | **📂 Open files**, several at a time |
| Paste | Take a screenshot (Win+Shift+S), then **Ctrl+V** in the window |
| Phone | **📱 From a phone** → scan the QR code with the phone camera (same Wi-Fi) → take pages → **Read them** |
| Copier | See section 5 |
| Open with | Right-click a file → Open with → INGODOCR, or drop files on the icon |

Jobs enter the **Queue** at once; the blue bar shows pages read; **Cancel** any time. Finished documents appear under
**Recent**, and with "Export as soon as a document is read" on (default) a searchable PDF + Word land in
`Documents\INGODOCR`.

> The first time you use the phone link, Windows may ask to let INGODOCR use the network: allow **private networks**
> only. The phone server runs only after you press the button, uses a random key in its address, and stops with
> **Stop phone link** or when the app closes.

### Document language: Thai, Chinese, Japanese, Korean

Under the open button is the **Document language** row: pick the language of the documents you are about to read
(each one also reads English mixed in).

| Language | Model | Size |
| --- | --- | --- |
| Thai · English (default) | OpenThai2.2-OCR-Text (iApp), comes with the app | — |
| Chinese (simplified, traditional) · Japanese · English | PP-OCRv6_small_rec (PaddlePaddle); reads vertical text, columns right to left | 20 MB download, once |
| Korean · English | korean_PP-OCRv5_mobile_rec (PaddlePaddle) | 13 MB download, once |

The first time you pick Chinese/Japanese or Korean the app asks, then downloads the pack from PaddlePaddle's Hugging
Face pages (Apache-2.0) and checks every file's SHA-256. Progress, cancel and remove are in **Settings → Document
language**. Only the model is downloaded; your documents go nowhere. The language you pick stays for the next jobs
until you change it.

## 3. Review and correct

**View/edit** opens the page with a box on every line (left) and the lines as text (right).

- **Yellow** lines are the ones the engine was unsure of; the number before a line is its confidence (%).
- Click a box to jump to its line; edit and press Enter. Edited lines get a green mark.
- **Text** shows the whole page; **JSON** is for developers.
- Click the title to rename the document (it names the exported files).

## 4. Export and copy

Buttons under the review: **PDF · Word · Excel · Markdown · TXT · All 5 · Copy · Folder**

- **Searchable PDF:** the original pages with invisible text on each word; Ctrl+F and copying Thai work.
- **Excel:** sheet "Pages" (each row of the page a row, each cell a cell) and sheet "Lines" (every line with its confidence).
- **Copy** pastes paragraphs and tables into Word, and matching cells into Excel.
- Originals are never overwritten: exporting `a.pdf` as PDF into its own folder writes `a (OCR).pdf`.

## 5. Copiers and scanners (scan folders)

1. **Settings → Scan folders → + Add folder**, pick a folder such as `D:\Scans`, then **Save**.
2. On the copier, set **Scan to Folder (SMB)** to that folder (share it in Windows: right-click → Properties → Sharing).
3. Scan away: each file the machine sends is read, exported in your formats, and moved into `done`.

The output folder cannot be inside a scan folder (the app refuses, or exports would be read again).
For an unattended office computer: `ingodocr.exe --watch` watches the folders without a window.

## 6. GODO

Click GODO's picture (bottom right) or **GODO** in the menu and type, for example "Summarise the latest document and
save it as a file", "Export the latest document to Excel", "Find invoice in every document". GODO shows every step it
takes (click one to see its result).

**Choose a brain** in **Settings → GODO's brain**:

| Choice | When |
| --- | --- |
| No brain | Default; OCR works fully, GODO knows plain commands (a quoted file path, "export docx", "queue") |
| On this computer | LM Studio, llama.cpp, llama-swap or Ollama is running (default `http://127.0.0.1:1234/v1`); nothing leaves the computer. **Load list** to pick a model |
| ChatGPT account | **Connect ChatGPT** opens OpenAI's page; sign in and enter the code the app shows. The sign-in stays on this computer |

On first start a small notice offers a brain (and the local server, when one answers). **✕** = never ask again; it is
always in Settings.

**Steps that ask first:** deleting a document, cancelling a job, reading over 50 pages, and (with ChatGPT) sending a
document's text to OpenAI. Tick **Go on without asking** to let GODO run straight through. GODO cannot change settings
or delete your original files.

## 7. Settings (all of them)

Mode (normal CPU / fast GPU) · document language and language packs · export formats + export at once · several dropped files = one document · output folder ·
scan folders · GODO's brain · days to keep documents in the app (default 30) · screen language and dark theme sit at
the bottom left.

## 8. Uninstall

Windows Settings → Apps → INGODOCR → Uninstall. Tick **delete app data** to also remove the documents kept in the app
and the ChatGPT sign-in. Your exports (Documents\INGODOCR) and original files stay.

## 9. Troubleshooting

| Problem | Do this |
| --- | --- |
| "Model missing" or "PDFium is missing" | Reinstall over the top |
| GPU mode does not start | The app reads on the CPU instead and says so; update the graphics driver |
| The phone cannot open the link | Same Wi-Fi for both, and allow INGODOCR in Windows Firewall (private networks) |
| GODO says the brain does not answer | Start the local server, or connect ChatGPT again |
| Check the install from PowerShell | `& "$env:LOCALAPPDATA\INGODOCR\ingodocr.exe" --cli doctor` |
| A language pack does not download | It needs the internet; press download again (a partial download is thrown away, nothing is left stuck) |

## 10. The Android app

1. Copy `INGODOCR-android.apk` to the phone (Android 7.0 or newer, 64-bit ARM: nearly every phone since 2017), tap it
   and allow "install unknown apps" once.
2. Open **INGODOCR**. It works at once: the Thai model is inside the app and everything is read on the phone itself.
3. **📂 Open files** picks PDF files or pictures (several at once) · **📷 Camera** opens the phone's camera; confirm the
   picture and the page joins the queue.
4. Exports go to the phone's **Documents/INGODOCR** (open them with the Files app and share them on). On Android 10
   and older they stay in the app's own storage.
5. Chinese, Japanese and Korean packs download as on the computer · GODO works with a ChatGPT account (the local
   brain is for the computer only).
6. Uninstall: long-press the icon → Uninstall. Documents kept in the app go with it; Documents/INGODOCR stays.

The phone has no GPU mode, scan folders or CLI (it reads on the phone's CPU; speed depends on the phone).
This build is signed with Android's test key: fine for installing by hand, not yet on the Play Store.
