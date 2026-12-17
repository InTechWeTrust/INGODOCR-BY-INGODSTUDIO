# INGODOCR CLI

> ภาษาไทยอยู่ด้านบน ฉบับภาษาอังกฤษอยู่ด้านล่าง → [English](#english)

## ภาษาไทย

`ingodocr.exe` เป็นโปรแกรมแบบหน้าต่าง (GUI) ทุกบิลด์ จึง **ไม่มีจอดำ (console) เด้งขึ้นมา** เวลาเรียกผ่าน `--cli`
คำตอบจะออกทาง pipe ที่ส่งมา หรือออกในเทอร์มินัลที่ใช้เรียก ถ้าเปิดจาก Explorer จะไม่มีอะไรเด้งขึ้นมาเลย

### คำสั่งสั้น

```powershell
ingodocr.exe --cli ocr scan1.png scan2.jpg --to pdf,docx
```

| ตัวเลือก | ความหมาย |
| --- | --- |
| `--to pdf,md,docx,xlsx,txt` หรือ `all` | ไฟล์ที่ต้องการ (ค่าเริ่มต้น `pdf,docx`) |
| `--out <โฟลเดอร์>` | ที่เก็บไฟล์ (ค่าเริ่มต้น: โฟลเดอร์เดียวกับรูป) |
| `--merge` | รวมทุกรูปเป็นเอกสารเดียว เรียงหน้าตามลำดับที่ให้ |
| `--text` | ใส่ข้อความที่อ่านได้ไว้ในคำตอบ JSON ด้วย |
| `--fast` | ใช้การ์ดจอ (DirectML) เฉพาะบิลด์ที่มี GPU ค่าเริ่มต้นคือ CPU |
| `--threads N` | จำนวนเธรด CPU |

คำสั่งอื่น: `formats`, `doctor` (ตรวจว่าเจอแพ็กโมเดลไหม), `version`

### คำขอ JSON ทาง stdin

```powershell
'{"op":"ocr","files":["C:\\scan\\a.png"],"to":["pdf","xlsx"],"merge":false,"text":true}' | ingodocr.exe --cli
```

### รหัสออก

`0` สำเร็จ · `1` ทำไม่สำเร็จ (ข้อผิดพลาดเป็น JSON ทาง stderr) · `2` ใส่คำสั่งผิด

### แพ็กโมเดล

ค้นหาตามลำดับ: ตัวแปร `INGODOCR_OPENTHAI` → `packs\OpenThai2.2-OCR-Text-20261127` ข้างโปรแกรม →
`%LOCALAPPDATA%\INGODOCR\packs\OpenThai2.2-OCR-Text-20261127`

### ไฟล์ที่ได้

| ไฟล์ | เนื้อหา |
| --- | --- |
| PDF | รูปหน้าเดิม + ชั้นข้อความที่มองไม่เห็นวางตรงคำ ค้นหาและคัดลอกได้ |
| DOCX | 1 แถวการอ่าน = 1 ย่อหน้า ช่องในแถวคั่นด้วยแท็บ ขึ้นหน้าใหม่ระหว่างหน้า |
| XLSX | ชีต Pages: 1 แถวการอ่าน = 1 แถว แต่ละบรรทัด (ช่องของตาราง) = 1 คอลัมน์ · ชีต Lines: หน้า แถว ข้อความ ความมั่นใจ |
| MD | ย่อหน้า และแถวที่จำนวนช่องเท่ากันติดกันตั้งแต่ 2 แถวขึ้นไปจะกลายเป็นตาราง |
| TXT | ข้อความตามลำดับการอ่าน คั่นหน้าด้วย form feed |

ตอนนี้รับไฟล์รูป (png, jpg, bmp, tif, webp) ส่วนการอ่าน PDF จะตามมาในรอบ P1

<a id="english"></a>

## English

`ingodocr.exe` is a windowed (GUI-subsystem) program in every build, so **no console window ever opens** for `--cli`.
Answers go to the pipe you give it, or into the terminal that started it; started from Explorer, nothing appears.

### Short commands

```powershell
ingodocr.exe --cli ocr scan1.png scan2.jpg --to pdf,docx
```

| Option | Meaning |
| --- | --- |
| `--to pdf,md,docx,xlsx,txt` or `all` | files to write (default `pdf,docx`) |
| `--out <folder>` | where to write them (default: beside each picture) |
| `--merge` | one document of all pictures, pages in the order given |
| `--text` | include the read text in the JSON answer |
| `--fast` | GPU (DirectML), in builds made with `--features gpu`; the default is CPU |
| `--threads N` | CPU threads |

Other commands: `formats`, `doctor` (is the model pack found?), `version`.

### One JSON request on stdin

```powershell
'{"op":"ocr","files":["C:\\scan\\a.png"],"to":["pdf","xlsx"],"merge":false,"text":true}' | ingodocr.exe --cli
```

### Exit codes

`0` done · `1` failed (the error is JSON on stderr) · `2` wrong arguments.

### Model pack

Looked for in order: `INGODOCR_OPENTHAI` → `packs\OpenThai2.2-OCR-Text-20261127` beside the program →
`%LOCALAPPDATA%\INGODOCR\packs\OpenThai2.2-OCR-Text-20261127`.

### Outputs

| File | Content |
| --- | --- |
| PDF | the page picture with an invisible text layer on each word: search, select and copy in place |
| DOCX | one paragraph per reading-order row, a row's cells apart by a tab, a page break between pages |
| XLSX | sheet Pages: one row per reading-order row, one column per line (a table's cells) · sheet Lines: page, row, text, confidence |
| MD | paragraphs; two or more consecutive rows with the same number of cells become a table |
| TXT | text in reading order, pages apart by a form feed |

Inputs today are pictures (png, jpg, bmp, tif, webp). Reading PDF files comes in P1.
