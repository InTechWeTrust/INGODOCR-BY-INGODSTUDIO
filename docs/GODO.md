# GODO (โกโด) · INGODOCR's agent

[ไทย](#ไทย) · [English](#english)

## ไทย

โกโดคือผู้ช่วยในแอป สั่งเป็นภาษาไทยหรืออังกฤษ โกโดทำงานทีละขั้นด้วยคำสั่งชุดเดียวกับ CLI
(อ่านไฟล์ ดูข้อความ ค้นหา ส่งออก บันทึกไฟล์ใหม่ เปลี่ยนชื่อ ยกเลิกงาน ลบเอกสาร อ่านสกิล) และแสดงทุกขั้นทันทีที่ทำ ทำงานแบบเดียวกับโกโดใน INGODVDO

| ส่วน | ทำอะไร |
| --- | --- |
| **สมองเริ่มต้น** | **GPT-6 Luna (`gpt-6-luna`) ระดับคิด high** ผ่านบัญชี ChatGPT ของคุณ (ตั้งค่า → สมองของ GODO → เชื่อมบัญชี) ยังไม่เชื่อม = โกโดตอบได้แค่คำสั่งง่าย ๆ และบอกวิธีเชื่อม ไม่มีอะไรส่งออกนอกเครื่อง |
| **สมองของแชตนี้** | รายการใต้หัวโกโด: ตามตั้งค่า · ไม่มีสมอง · ในเครื่องนี้ · GPT · ชื่อรุ่น (พร้อมระดับคิด low/medium/high) |
| **☰ แชตก่อนหน้า** | เปิดแชตเก่าคุยต่อ หรือลบ (ไปถังขยะ) แชตเก็บใน `<ข้อมูลแอป>\godo` |
| **＋** | เริ่มแชตใหม่ |
| **หยุด** | จบรอบนี้หลังขั้นที่ทำอยู่ |
| **16 รอบ** | คำขอหนึ่งใช้สมองได้ 16 รอบ (64 รอบเมื่อติ๊ก ทำต่อเองไม่ต้องถาม) ครบแล้วโกโดพัก พิมพ์ "ทำต่อ" |
| **แชตยาว** | ข้อความเก่าถูกย่อเป็นสรุปสั้น ๆ ให้สมองอ่านต่อได้ |
| **ถามก่อน** | ลบเอกสาร ยกเลิกงาน อ่านเกิน 50 หน้า และส่งข้อความในเอกสารไป ChatGPT |
| **สกิล** | ตั้งค่า → สกิลของ GODO: ติดตั้งจากไฟล์ `.skill` / `.zip` หรือโฟลเดอร์ที่มี `SKILL.md` ถอนแล้วไปถังขยะ โกโดอ่านด้วย `skill_read` ก่อนงานหลายขั้น แอปติดตั้ง `ingodocr-workflow` (ลำดับงานและกฎของบ้าน) ให้ครั้งเดียว ถอนแล้วไม่กลับมาเอง |

## English

GODO is the assistant inside the app. Give orders in Thai or English. It works step by step with the same operations as
the CLI (read files, a document's text, search, export, save a new file, rename, cancel a job, delete a document, read a
skill) and shows every step as it happens. It works like GODO in INGODVDO.

| Part | What it does |
| --- | --- |
| **Default brain** | **GPT-6 Luna (`gpt-6-luna`) at high effort** through your ChatGPT account (Settings → GODO's brain → Connect). Not connected = GODO answers plain commands and says how to connect; nothing leaves the computer |
| **This chat's brain** | The list under GODO's header: As in Settings · No brain · This PC · GPT · a model (with low/medium/high effort) |
| **☰ Earlier chats** | Reopen an earlier chat and go on, or delete it (Recycle Bin). Chats are kept in `<app data>\godo` |
| **＋** | New chat |
| **Stop** | Ends the turn after the current step |
| **16 rounds** | One request may use 16 brain rounds (64 with *Go on without asking*); then GODO pauses: say "continue" |
| **Long chats** | Older messages are folded into a short summary the brain reads |
| **Asks first** | Deleting a document, cancelling a job, reading over 50 pages, and sending a document's text to ChatGPT |
| **Skills** | Settings → GODO's skills: install a `.skill` / `.zip` or a folder with `SKILL.md`; uninstall goes to the Recycle Bin. GODO reads them with `skill_read` before a job of several steps. The app installs its own `ingodocr-workflow` (order of operations and house rules) once; uninstalled, it stays out |

CLI: `godo`, `godo_sessions`, `godo_open`, `godo_delete`, `skills`, `install_skill`, `uninstall_skill`,
`install_default_skills`, `skill_read` ([CLI.md](CLI.md)).
