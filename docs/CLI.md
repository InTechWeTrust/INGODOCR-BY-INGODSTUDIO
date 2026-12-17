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

คำสั่งอื่น: `formats`, `doctor` (ตรวจแพ็กโมเดล PDFium และโฟลเดอร์ข้อมูล), `version`, `board` (คิวและเอกสารในแอป),
`godo <ข้อความ>` (สั่งโกโดด้วยสมองที่เลือกไว้ในตั้งค่า)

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
| `read_files` | `files[]`, `merge`, `to[]` | อ่านเข้าแอป รอเสร็จ (ไม่เกิน 2 นาที) ส่งออกไปโฟลเดอร์ผลลัพธ์ |
| `document` | `id` | ข้อความของเอกสาร |
| `search` | `query` | บรรทัดที่พบในทุกเอกสาร |
| `export` | `id`, `to[]` | เขียนไฟล์ลงโฟลเดอร์ผลลัพธ์ |
| `save_text` | `name`, `text`, `ext` (`md`/`txt`) | บันทึกไฟล์ใหม่ (ไม่ทับไฟล์เดิม) |
| `rename`, `delete_document`, `cancel_job` | `id` / `job` | เปลี่ยนชื่อ / ลบสำเนาในแอป / ยกเลิกงาน |
| `get_settings`, `save_settings` | `settings` (ใส่เฉพาะฟิลด์ที่จะเปลี่ยน) | อ่าน/บันทึกการตั้งค่า |
| `godo` | `message`, `session`, `autopilot` หรือ `session` + `approve` | คุยกับโกโด; `outcome`: `replied`, `approval` (รอคำตอบ), `brain_trouble`, `stopped` |

ข้อมูลของแอปอยู่ที่ `%LOCALAPPDATA%\com.ingodstudio.ingodocr` (ตั้ง `INGODOCR_DATA` เพื่อใช้ที่อื่น)

### รหัสออก

`0` สำเร็จ · `1` ทำไม่สำเร็จ (ข้อผิดพลาดเป็น JSON ทาง stderr) · `2` ใส่คำสั่งผิด

### แพ็กโมเดล

ค้นหาตามลำดับ: ตัวแปร `INGODOCR_OPENTHAI` → `packs\OpenThai2.2-OCR-Text-20261127` ข้างโปรแกรม (ที่ตัวติดตั้งวางไว้) →
`%LOCALAPPDATA%\INGODOCR\packs\OpenThai2.2-OCR-Text-20261127` · PDFium: `INGODOCR_PDFIUM` → ข้างโปรแกรม → `third-party\pdfium`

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

Other commands: `formats`, `doctor` (model pack, PDFium, data folder), `version`, `board` (the app's queue and
documents), `godo <message>` (GODO with the brain chosen in Settings).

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
| `read_files` | `files[]`, `merge`, `to[]` | reads into the app, waits (up to 2 minutes), exports into the output folder |
| `document` | `id` | a document's text |
| `search` | `query` | matching lines in every document |
| `export` | `id`, `to[]` | writes files into the output folder |
| `save_text` | `name`, `text`, `ext` (`md`/`txt`) | saves a new file (never overwrites) |
| `rename`, `delete_document`, `cancel_job` | `id` / `job` | rename / remove the app's copy / cancel |
| `get_settings`, `save_settings` | `settings` (only the fields to change) | read / save settings |
| `godo` | `message`, `session`, `autopilot`, or `session` + `approve` | talk to GODO; `outcome`: `replied`, `approval` (waiting for an answer), `brain_trouble`, `stopped` |

The app's data lives in `%LOCALAPPDATA%\com.ingodstudio.ingodocr` (set `INGODOCR_DATA` for another place).

### Exit codes

`0` done · `1` failed (the error is JSON on stderr) · `2` wrong arguments.

### Model pack

Looked for in order: `INGODOCR_OPENTHAI` → `packs\OpenThai2.2-OCR-Text-20261127` beside the program (where the installer
puts it) → `%LOCALAPPDATA%\INGODOCR\packs\OpenThai2.2-OCR-Text-20261127`. PDFium: `INGODOCR_PDFIUM` → beside the program →
`third-party\pdfium`.

### Outputs

| File | Content |
| --- | --- |
| PDF | the page picture with an invisible text layer on each word: search, select and copy in place |
| DOCX | one paragraph per reading-order row, a row's cells apart by a tab, a page break between pages |
| XLSX | sheet Pages: one row per reading-order row, one column per line (a table's cells) · sheet Lines: page, row, text, confidence |
| MD | paragraphs; two or more consecutive rows with the same number of cells become a table |
| TXT | text in reading order, pages apart by a form feed |

Inputs: PDF files (every page, rendered at 300 DPI by PDFium) and pictures (png, jpg, bmp, tif, webp).
