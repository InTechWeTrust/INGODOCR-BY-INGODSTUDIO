# INGODOCR CLI

> ภาษาไทยอยู่ด้านบน ฉบับภาษาอังกฤษอยู่ด้านล่าง → [English](#english)

## ภาษาไทย

`ingodocr.exe` เป็นโปรแกรมแบบหน้าต่าง (GUI) ทุกบิลด์ จึง **ไม่มีจอดำ (console) เด้งขึ้นมา** เวลาเรียกผ่าน `--cli`
คำตอบจะออกทาง pipe ที่ส่งมา หรือออกในเทอร์มินัลที่ใช้เรียก ถ้าเปิดจาก Explorer จะไม่มีอะไรเด้งขึ้นมาเลย

### คำสั่งสั้น

```powershell
ingodocr.exe --cli ocr scan.pdf photo.jpg --to pdf,docx
```

| ตัวเลือก | ความหมาย |
| --- | --- |
| `--to pdf,md,docx,xlsx,txt` หรือ `all` | ไฟล์ที่ต้องการ (ค่าเริ่มต้น `pdf,docx`) |
| `--out <โฟลเดอร์>` | ที่เก็บไฟล์ (ค่าเริ่มต้น: โฟลเดอร์เดียวกับไฟล์ต้นฉบับ; ไม่เขียนทับต้นฉบับ: `a.pdf` → `a (OCR).pdf`) |
| `--merge` | รวมทุกไฟล์เป็นเอกสารเดียว เรียงหน้าตามลำดับที่ให้ |
| `--text` | ใส่ข้อความที่อ่านได้ไว้ในคำตอบ JSON ด้วย |
| `--fast` | ใช้การ์ดจอ (DirectML) เฉพาะบิลด์ที่มี GPU ค่าเริ่มต้นคือ CPU |
| `--threads N` | จำนวนเธรด CPU |
| `--lang th\|zh-ja\|ko` | ภาษาเอกสาร: `th` ไทย·อังกฤษ (ค่าเริ่ม), `zh-ja` จีน·ญี่ปุ่น·อังกฤษ (รวมแนวตั้ง), `ko` เกาหลี·อังกฤษ · ชื่ออื่นที่รับได้ เช่น `zh`, `ja`, `cjk`, `kr` · ภาษาที่ไม่รู้จักออกด้วยรหัส 2 |

คำสั่งอื่น: `formats`, `doctor` (ตรวจโมเดล PDFium และโฟลเดอร์ข้อมูล), `version`, `board` (คิวและเอกสารในแอป),
`godo <ข้อความ>` (สั่งโกโดด้วยสมองของโกโด ค่าเริ่ม GPT-6 Luna high), `skills` (สกิลของโกโด), `models` (โมเดลของแต่ละภาษา มีแล้วหรือยัง และลิงก์ดาวน์โหลด),
`models scan` (จัดไฟล์ที่วางในโฟลเดอร์ Models เข้าที่ ดูหัวข้อโมเดล), `models remove <ภาษา>`

อื่น ๆ ที่ไม่ต้องใช้ `--cli`:

| คำสั่ง | ผล |
| --- | --- |
| `ingodocr.exe ไฟล์1.pdf ไฟล์2.jpg` | เปิดหน้าต่างแล้วอ่านไฟล์ทันที (ถ้าแอปเปิดอยู่แล้ว ไฟล์ไปเข้าคิวของหน้าต่างเดิม) |
| `ingodocr.exe --watch` | เฝ้าโฟลเดอร์รับสแกนตามตั้งค่าโดยไม่เปิดหน้าต่าง พิมพ์ JSON 1 บรรทัดต่องานที่จบ หยุดด้วย Ctrl+C |

### คำขอ JSON ทาง stdin

```powershell
'{"op":"ocr","files":["C:\\scan\\a.pdf"],"to":["pdf","xlsx"],"merge":false,"text":true}' | ingodocr.exe --cli
```

`ocr` ไม่แตะข้อมูลของแอป ส่วน op ด้านล่างทำงานกับเอกสารในแอป (ชุดเดียวกับเครื่องมือของโกโด) คำตอบเป็น `{"ok":true,"result":...}`

| `op` | ฟิลด์ | ผล |
| --- | --- | --- |
| `board` | — | คิวงานและเอกสารล่าสุด |
| `read_files` | `files[]`, `merge`, `to[]`, `lang` | อ่านเข้าแอป รอเสร็จ (ไม่เกิน 2 นาที) ส่งออกไปโฟลเดอร์ผลลัพธ์ · ไม่ใส่ `lang` = ภาษาในตั้งค่า |
| `packs`, `scan_models`, `remove_pack` | — / — / `lang` | โมเดลของแต่ละภาษาและลิงก์ / สแกนโฟลเดอร์ Models (`installed`, `waiting`, `unknown`) / ลบโมเดล |
| `document` | `id` | ข้อความของเอกสาร |
| `search` | `query` | บรรทัดที่พบในทุกเอกสาร |
| `export` | `id`, `to[]` | เขียนไฟล์ลงโฟลเดอร์ผลลัพธ์ |
| `save_text` | `name`, `text`, `ext` (`md`/`txt`) | บันทึกไฟล์ใหม่ (ไม่ทับไฟล์เดิม) |
| `rename`, `delete_document`, `cancel_job` | `id` / `job` | เปลี่ยนชื่อ / ลบสำเนาในแอป / ยกเลิกงาน |
| `get_settings`, `save_settings` | `settings` (ใส่เฉพาะฟิลด์ที่จะเปลี่ยน) | อ่าน/บันทึกการตั้งค่า |
| `godo` | `message`, `session`, `autopilot` หรือ `session` + `approve` | คุยกับโกโด (สมองเริ่มต้น GPT-6 Luna high); `outcome`: `replied`, `approval` (รอคำตอบ), `paused` (ครบ 16 รอบ พิมพ์ทำต่อ), `stopped`, `brain_trouble` |
| `godo_sessions` · `godo_open` · `godo_delete` | `session` (สองตัวหลัง) | แชตที่เก็บไว้ ใหม่สุดก่อน · เปิดดูทั้งแชต · ลบ (ไปถังขยะ) |
| `skills` · `install_skill` · `uninstall_skill` · `install_default_skills` | `path` / `name` | สกิลของโกโด · ติดตั้งจาก `.skill`/`.zip`/โฟลเดอร์ · ถอน (ไปถังขยะ) · ใส่สกิลเริ่มต้นคืน |
| `skill_read` | `name`, `file` (ไม่ใส่ = `SKILL.md`) | อ่านสกิล |
| `chatgpt_login` | | เชื่อมบัญชี ChatGPT แบบเดียวกับปุ่มในตั้งค่า: พิมพ์ลิงก์และรหัส รอจนกด Allow (ไม่เกิน 15 นาที) · คำสั่งสั้น `login` |

ข้อมูลของแอปอยู่ที่ `%LOCALAPPDATA%\com.ingodstudio.ingodocr` (ตั้ง `INGODOCR_DATA` เพื่อใช้ที่อื่น)

### รหัสออก

`0` สำเร็จ · `1` ทำไม่สำเร็จ (ข้อผิดพลาดเป็น JSON ทาง stderr) · `2` ใส่คำสั่งผิด

### โมเดล

INGODOCR ไม่แจกโมเดลและไม่ดาวน์โหลดให้ โหลดไฟล์เองจากหน้าของเจ้าของ (ลิงก์ใน [README หัวข้อโมเดล](../README.md) หรือ `models` ในช่อง `files[].url`)
วางใน **โฟลเดอร์ Models** `%LOCALAPPDATA%\com.ingodstudio.ingodocr\models` แบบไม่ต้องมีโฟลเดอร์ย่อย แล้วสั่ง `models scan`
แอปตรวจขนาดและ SHA-256 แล้วย้ายเข้า `models\<ชื่อโมเดล>` เอง

ค้นหาโมเดลตามลำดับ: ตัวแปร `INGODOCR_OPENTHAI` (เฉพาะโมเดลไทย) → โฟลเดอร์ Models (ตั้ง `INGODOCR_PACKS` เพื่อใช้ที่อื่น) →
`packs` ข้างโปรแกรม → `%LOCALAPPDATA%\INGODOCR\packs` · PDFium: `INGODOCR_PDFIUM` → ข้างโปรแกรม → `third-party\pdfium`
โมเดลจีน·ญี่ปุ่นและเกาหลี (`PP-OCRv6_small_rec`, `korean_PP-OCRv5_mobile_rec`) ใช้ `det.onnx` ของ OpenThai หาบรรทัด
และมี `rec.onnx`, `rec_dict.txt`, `inference.yml`, `config.json`, LICENSE, NOTICE

### ไฟล์ที่ได้

| ไฟล์ | เนื้อหา |
| --- | --- |
| PDF | รูปหน้าเดิม + ชั้นข้อความที่มองไม่เห็นวางตรงคำ ค้นหาและคัดลอกได้ |
| DOCX | 1 แถวการอ่าน = 1 ย่อหน้า ช่องในแถวคั่นด้วยแท็บ ขึ้นหน้าใหม่ระหว่างหน้า |
| XLSX | ชีต Pages: 1 แถวการอ่าน = 1 แถว แต่ละบรรทัด (ช่องของตาราง) = 1 คอลัมน์ · ชีต Lines: หน้า แถว ข้อความ ความมั่นใจ |
| MD | ย่อหน้า และแถวที่จำนวนช่องเท่ากันติดกันตั้งแต่ 2 แถวขึ้นไปจะกลายเป็นตาราง |
| TXT | ข้อความตามลำดับการอ่าน คั่นหน้าด้วย form feed |

รับไฟล์ PDF (ทุกหน้า แปลงเป็นภาพ 300 DPI ด้วย PDFium) และรูป (png, jpg, bmp, tif, webp)

<a id="english"></a>

## English

`ingodocr.exe` is a windowed (GUI-subsystem) program in every build, so **no console window ever opens** for `--cli`.
Answers go to the pipe you give it, or into the terminal that started it; started from Explorer, nothing appears.

### Short commands

```powershell
ingodocr.exe --cli ocr scan.pdf photo.jpg --to pdf,docx
```

| Option | Meaning |
| --- | --- |
| `--to pdf,md,docx,xlsx,txt` or `all` | files to write (default `pdf,docx`) |
| `--out <folder>` | where to write them (default: beside each input; never over the input: `a.pdf` → `a (OCR).pdf`) |
| `--merge` | one document of all inputs, pages in the order given |
| `--text` | include the read text in the JSON answer |
| `--fast` | GPU (DirectML), in builds made with `--features gpu`; the default is CPU |
| `--threads N` | CPU threads |
| `--lang th\|zh-ja\|ko` | document language: `th` Thai·English (default), `zh-ja` Chinese·Japanese·English (vertical too), `ko` Korean·English · also `zh`, `ja`, `cjk`, `kr` · an unknown one exits with 2 |

Other commands: `formats`, `doctor` (models, PDFium, data folder), `version`, `board` (the app's
queue and documents), `godo <message>` (GODO with its brain, GPT-6 Luna high by default), `skills` (GODO's skills), `models` (each language's model, whether
it is in place, and its download links), `models scan` (puts the files dropped in the Models folder in place; see
Models), `models remove <language>`.

Without `--cli`:

| Command | Does |
| --- | --- |
| `ingodocr.exe file1.pdf file2.jpg` | opens the window and reads the files (when the app is already open, they join its queue) |
| `ingodocr.exe --watch` | watches the scan folders from Settings without a window; one JSON line per finished job; stop with Ctrl+C |

### One JSON request on stdin

```powershell
'{"op":"ocr","files":["C:\\scan\\a.pdf"],"to":["pdf","xlsx"],"merge":false,"text":true}' | ingodocr.exe --cli
```

`ocr` leaves the app's data alone. The ops below work on the documents kept in the app (the same set as GODO's tools);
the answer is `{"ok":true,"result":...}`.

| `op` | Fields | Does |
| --- | --- | --- |
| `board` | — | the queue and recent documents |
| `read_files` | `files[]`, `merge`, `to[]`, `lang` | reads into the app, waits (up to 2 minutes), exports into the output folder · no `lang` = the settings' language |
| `packs`, `scan_models`, `remove_pack` | — / — / `lang` | each language's model and links / scan the Models folder (`installed`, `waiting`, `unknown`) / remove a model |
| `document` | `id` | a document's text |
| `search` | `query` | matching lines in every document |
| `export` | `id`, `to[]` | writes files into the output folder |
| `save_text` | `name`, `text`, `ext` (`md`/`txt`) | saves a new file (never overwrites) |
| `rename`, `delete_document`, `cancel_job` | `id` / `job` | rename / remove the app's copy / cancel |
| `get_settings`, `save_settings` | `settings` (only the fields to change) | read / save settings |
| `godo` | `message`, `session`, `autopilot`, or `session` + `approve` | talk to GODO (default brain GPT-6 Luna, high); `outcome`: `replied`, `approval` (waiting for an answer), `paused` (16 rounds used: say continue), `stopped`, `brain_trouble` |
| `godo_sessions` · `godo_open` · `godo_delete` | `session` (the last two) | saved chats, newest first · one whole chat · delete (Recycle Bin) |
| `skills` · `install_skill` · `uninstall_skill` · `install_default_skills` | `path` / `name` | GODO's skills · install a `.skill`/`.zip`/folder · uninstall (Recycle Bin) · put the default skill back |
| `skill_read` | `name`, `file` (default `SKILL.md`) | read a skill |
| `chatgpt_login` | | connect ChatGPT as Settings does: prints the link and code, waits for Allow (15 minutes at most) · short command `login` |

The app's data lives in `%LOCALAPPDATA%\com.ingodstudio.ingodocr` (set `INGODOCR_DATA` for another place).

### Exit codes

`0` done · `1` failed (the error is JSON on stderr) · `2` wrong arguments.

### Models

INGODOCR does not distribute models and does not download them. Download the files from their owners' pages (links in
the [README, Models](../README.md) or in `models`' `files[].url`), drop them into the **Models folder**
`%LOCALAPPDATA%\com.ingodstudio.ingodocr\models` (no sub-folders), and run `models scan`: the app checks sizes and
SHA-256 and moves them into `models\<model name>` itself.

Models are looked for in order: `INGODOCR_OPENTHAI` (the Thai model only) → the Models folder (set `INGODOCR_PACKS` for
another place) → `packs` beside the program → `%LOCALAPPDATA%\INGODOCR\packs`. PDFium: `INGODOCR_PDFIUM` → beside the
program → `third-party\pdfium`. The Chinese·Japanese and Korean models (`PP-OCRv6_small_rec`,
`korean_PP-OCRv5_mobile_rec`) find lines with OpenThai's `det.onnx` and hold `rec.onnx`, `rec_dict.txt`,
`inference.yml`, `config.json`, LICENSE and NOTICE.

### Outputs

| File | Content |
| --- | --- |
| PDF | the page picture with an invisible text layer on each word: search, select and copy in place |
| DOCX | one paragraph per reading-order row, a row's cells apart by a tab, a page break between pages |
| XLSX | sheet Pages: one row per reading-order row, one column per line (a table's cells) · sheet Lines: page, row, text, confidence |
| MD | paragraphs; two or more consecutive rows with the same number of cells become a table |
| TXT | text in reading order, pages apart by a form feed |

Inputs: PDF files (every page, rendered at 300 DPI by PDFium) and pictures (png, jpg, bmp, tif, webp).
