# คู่มือ INGODOCR · INGODOCR manual

> **ภาษาไทยอยู่ด้านบน → [English below](#english)** · รุ่น 0.1.0

<a id="thai"></a>

## ภาษาไทย

### 1. ติดตั้ง

1. ดับเบิลคลิก `INGODOCR_0.1.0_x64-setup.exe` แล้วกดถัดไปจนจบ (ติดตั้งให้ผู้ใช้คนเดียว ไม่ถามสิทธิ์ผู้ดูแล)
2. เปิด **INGODOCR** จากเมนู Start ใช้ได้ทันที ไม่ต้องดาวน์โหลดอะไรเพิ่ม (โมเดลภาษาไทย/อังกฤษมากับตัวติดตั้ง)

### 2. อ่านเอกสาร

| วิธี | ทำอย่างไร |
| --- | --- |
| ลากวาง | ลากไฟล์ PDF รูป หรือทั้งโฟลเดอร์ มาวางที่หน้าต่าง |
| เปิดไฟล์ | กด **📂 เปิดไฟล์** แล้วเลือกได้หลายไฟล์ |
| วางรูป | จับภาพหน้าจอ (Win+Shift+S) แล้วกด **Ctrl+V** ในหน้าต่าง |
| มือถือ | กด **📱 ถ่ายจากมือถือ** → สแกน QR ด้วยกล้องมือถือ (Wi-Fi เดียวกัน) → ถ่ายทีละหน้า → **ส่งให้อ่าน** |
| เครื่องถ่ายเอกสาร | ดูข้อ 5 |
| เปิดด้วย | คลิกขวาไฟล์ → Open with → INGODOCR หรือลากไฟล์ไปวางบนไอคอน |

งานเข้า **คิวงาน** ทันที แถบสีฟ้าบอกหน้าที่อ่านไปแล้ว กด **ยกเลิก** ได้ตลอด เสร็จแล้วเอกสารขึ้นใน **ล่าสุด**
และถ้าเปิด "ส่งออกให้เองทันที" ไว้ (ค่าเริ่ม) จะได้ไฟล์ PDF ค้นหาได้ + Word ใน `Documents\INGODOCR` ทันที

> ครั้งแรกที่ใช้มือถือ Windows อาจถาม "อนุญาตให้ INGODOCR ใช้เครือข่าย" ให้กดอนุญาตเฉพาะ **เครือข่ายส่วนตัว**
> เซิร์ฟเวอร์มือถือเปิดเฉพาะตอนกดปุ่ม ใช้รหัสสุ่มในลิงก์ และปิดเมื่อกด **ปิดการเชื่อมมือถือ** หรือปิดแอป

### 3. ตรวจทานและแก้

กด **ดู/แก้** ที่เอกสาร: ซ้ายคือภาพหน้าพร้อมกรอบทุกบรรทัด ขวาคือข้อความทีละบรรทัด

- บรรทัด **สีเหลือง** = เครื่องไม่มั่นใจ ควรดู · ตัวเลขหน้าบรรทัดคือความมั่นใจ (%)
- คลิกกรอบบนภาพเพื่อไปที่บรรทัดนั้น แก้ข้อความแล้วกด Enter บรรทัดที่แก้แล้วมีแถบสีเขียว
- แท็บ **ข้อความ** ดูทั้งหน้า แท็บ **JSON** สำหรับผู้พัฒนา
- คลิกชื่อเอกสารด้านบนเพื่อเปลี่ยนชื่อ (ใช้เป็นชื่อไฟล์ตอนส่งออก)

### 4. ส่งออกและคัดลอก

ปุ่มล่างหน้าตรวจทาน: **PDF · Word · Excel · Markdown · TXT · ครบ 5 แบบ · คัดลอก · โฟลเดอร์**

- **PDF ค้นหาได้:** ภาพเดิมทุกหน้า + ข้อความที่มองไม่เห็นวางตรงคำ ค้น (Ctrl+F) และคัดลอกภาษาไทยได้
- **Excel:** ชีต "Pages" แต่ละแถวของหน้าเป็นแถว แต่ละช่องเป็นเซลล์ · ชีต "Lines" ทุกบรรทัดพร้อมความมั่นใจ
- **คัดลอก:** วางใน Word ได้ย่อหน้าและตาราง วางใน Excel ได้ช่องตรงกัน
- ไฟล์เดิมไม่ถูกเขียนทับ: ถ้าส่งออก `a.pdf` ไปที่เดียวกับต้นฉบับ จะได้ `a (OCR).pdf`

### 5. เครื่องถ่ายเอกสารและสแกนเนอร์ (โฟลเดอร์รับสแกน)

1. **ตั้งค่า → โฟลเดอร์รับสแกน → + เพิ่มโฟลเดอร์** เลือกโฟลเดอร์ เช่น `D:\Scans` แล้วกด **บันทึก**
2. ที่เครื่องถ่ายเอกสาร ตั้ง **Scan to Folder (SMB)** ให้บันทึกลงโฟลเดอร์นั้น (แชร์โฟลเดอร์ผ่าน Windows: คลิกขวา → Properties → Sharing)
3. สแกนรัวได้เลย แต่ละไฟล์ที่เครื่องส่งมาถูกอ่านเอง ส่งออกตามรูปแบบที่ตั้งไว้ แล้วย้ายต้นฉบับไปโฟลเดอร์ `done`

ข้อห้าม: โฟลเดอร์ผลลัพธ์ต้องไม่อยู่ในโฟลเดอร์รับสแกน (แอปจะไม่ยอมบันทึก เพราะไฟล์ที่ส่งออกจะถูกอ่านซ้ำ)
เครื่องกลางที่ไม่มีคนนั่ง: `ingodocr.exe --watch` เฝ้าโฟลเดอร์โดยไม่เปิดหน้าต่าง

### 6. โกโด (GODO)

กดรูปโกโดมุมขวาล่าง หรือ **GODO** ในเมนูซ้าย แล้วพิมพ์ เช่น "สรุปเอกสารล่าสุดแล้วบันทึกเป็นไฟล์", "ส่งออกเอกสารล่าสุดเป็น Excel",
"หาคำว่า ใบแจ้งหนี้ ในทุกเอกสาร" โกโดแสดงทุกขั้นที่ทำ (คลิกเพื่อดูผล)

**เลือกสมอง** ที่ **ตั้งค่า → สมองของ GODO**:

| ตัวเลือก | ใช้เมื่อ |
| --- | --- |
| ไม่ใช้สมอง | ค่าเริ่ม OCR ใช้ได้ครบ โกโดเข้าใจแค่คำสั่งง่าย ๆ (วางพาธไฟล์ในเครื่องหมาย " ", "ส่งออก docx", "คิว") |
| ในเครื่อง | มี LM Studio, llama.cpp, llama-swap หรือ Ollama เปิดอยู่ (ค่าเริ่ม `http://127.0.0.1:1234/v1`) ข้อความไม่ออกนอกเครื่อง กด **โหลดรายการ** เพื่อเลือกโมเดล |
| บัญชี ChatGPT | กด **เชื่อมบัญชี ChatGPT** หน้าเว็บ OpenAI จะเปิด ลงชื่อแล้วใส่รหัสที่แอปแสดง แอปเก็บการลงชื่อไว้ในเครื่องนี้เท่านั้น |

ครั้งแรกที่เปิดแอป จะมีการแจ้งเตือนเล็ก ๆ ชวนเลือกสมอง (ถ้าพบเซิร์ฟเวอร์ในเครื่อง จะเสนอให้ใช้ตัวนั้น) กด **✕** = ไม่ถามอีก
เปิดเองได้ภายหลังที่ตั้งค่า

**ขั้นที่ถามก่อน:** ลบเอกสาร ยกเลิกงาน อ่านเกิน 50 หน้า และ (เมื่อสมองเป็น ChatGPT) ส่งข้อความในเอกสารไป OpenAI
ติ๊ก **ทำต่อเองไม่ต้องถาม** ถ้าไว้ใจให้ทำรวดเดียว · โกโดแก้การตั้งค่าไม่ได้ และไม่ลบไฟล์ต้นฉบับ

### 7. ตั้งค่า (มีแค่นี้)

โหมด (ปกติ CPU / เร็ว GPU) · รูปแบบส่งออก + ส่งออกเองทันที · วางหลายไฟล์ = เอกสารเดียว · โฟลเดอร์ผลลัพธ์ ·
โฟลเดอร์รับสแกน · สมองของ GODO · เก็บเอกสารในแอปกี่วัน (ค่าเริ่ม 30) · ภาษาหน้าจอและธีมมืด/สว่างอยู่มุมซ้ายล่าง

### 8. ถอนการติดตั้ง

Windows → ตั้งค่า → แอป → INGODOCR → ถอนการติดตั้ง ติ๊ก **ลบข้อมูลแอป** ถ้าจะลบเอกสารที่เก็บในแอปและการลงชื่อ ChatGPT ด้วย
ไฟล์ที่ส่งออกไว้ (Documents\INGODOCR) และไฟล์ต้นฉบับของคุณไม่ถูกลบ

### 9. แก้ปัญหา

| อาการ | ทำอย่างนี้ |
| --- | --- |
| ขึ้น "ไม่พบโมเดล" หรือ "ไม่พบ PDFium" | ติดตั้งใหม่ทับ |
| โหมด GPU ไม่ทำงาน | แอปอ่านด้วย CPU แทนเองและแจ้งเตือน อัปเดตไดรเวอร์การ์ดจอ |
| มือถือเปิดลิงก์ไม่ได้ | มือถือและคอมต้องอยู่ Wi-Fi เดียวกัน และอนุญาต INGODOCR ใน Windows Firewall (เครือข่ายส่วนตัว) |
| โกโดตอบ "สมองไม่ตอบ" | เปิดเซิร์ฟเวอร์ในเครื่อง หรือเชื่อมบัญชี ChatGPT ใหม่ |
| ตรวจเครื่องจาก PowerShell | `& "$env:LOCALAPPDATA\INGODOCR\ingodocr.exe" --cli doctor` |

<a id="english"></a>

## English

### 1. Install

1. Double-click `INGODOCR_0.1.0_x64-setup.exe` and click through (per-user, no administrator rights).
2. Open **INGODOCR** from Start. It works at once; the Thai/English model comes with the installer.

### 2. Read documents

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

### 3. Review and correct

**View/edit** opens the page with a box on every line (left) and the lines as text (right).

- **Yellow** lines are the ones the engine was unsure of; the number before a line is its confidence (%).
- Click a box to jump to its line; edit and press Enter. Edited lines get a green mark.
- **Text** shows the whole page; **JSON** is for developers.
- Click the title to rename the document (it names the exported files).

### 4. Export and copy

Buttons under the review: **PDF · Word · Excel · Markdown · TXT · All 5 · Copy · Folder**

- **Searchable PDF:** the original pages with invisible text on each word; Ctrl+F and copying Thai work.
- **Excel:** sheet "Pages" (each row of the page a row, each cell a cell) and sheet "Lines" (every line with its confidence).
- **Copy** pastes paragraphs and tables into Word, and matching cells into Excel.
- Originals are never overwritten: exporting `a.pdf` as PDF into its own folder writes `a (OCR).pdf`.

### 5. Copiers and scanners (scan folders)

1. **Settings → Scan folders → + Add folder**, pick a folder such as `D:\Scans`, then **Save**.
2. On the copier, set **Scan to Folder (SMB)** to that folder (share it in Windows: right-click → Properties → Sharing).
3. Scan away: each file the machine sends is read, exported in your formats, and moved into `done`.

The output folder cannot be inside a scan folder (the app refuses, or exports would be read again).
For an unattended office computer: `ingodocr.exe --watch` watches the folders without a window.

### 6. GODO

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

### 7. Settings (all of them)

Mode (normal CPU / fast GPU) · export formats + export at once · several dropped files = one document · output folder ·
scan folders · GODO's brain · days to keep documents in the app (default 30) · screen language and dark theme sit at
the bottom left.

### 8. Uninstall

Windows Settings → Apps → INGODOCR → Uninstall. Tick **delete app data** to also remove the documents kept in the app
and the ChatGPT sign-in. Your exports (Documents\INGODOCR) and original files stay.

### 9. Troubleshooting

| Problem | Do this |
| --- | --- |
| "Model missing" or "PDFium is missing" | Reinstall over the top |
| GPU mode does not start | The app reads on the CPU instead and says so; update the graphics driver |
| The phone cannot open the link | Same Wi-Fi for both, and allow INGODOCR in Windows Firewall (private networks) |
| GODO says the brain does not answer | Start the local server, or connect ChatGPT again |
| Check the install from PowerShell | `& "$env:LOCALAPPDATA\INGODOCR\ingodocr.exe" --cli doctor` |
