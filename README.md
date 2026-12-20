# MaxPlus Hub

TUI (Terminal User Interface) สำหรับจัดการ API key และดู credit บน [MaxPlus AI](https://api.maxplus-ai.cc) พัฒนาด้วย Rust + Ratatui

## Requirements

- Rust 1.75+ (สำหรับ build)
- เชื่อมต่ออินเทอร์เน็ตได้ (เรียก api.maxplus-ai.cc)
- [opencode](https://opencode.ai) CLI — `npm install -g opencode-ai`
- OpenCode Desktop (ถ้าใช้ Desktop launch) — `brew install --cask opencode-desktop`

## ติดตั้งและรัน

### วิธีที่ 1 — Install เป็น global command (แนะนำ)

ติดตั้งครั้งเดียว แล้วเรียก `maxplus-hub` ได้จาก terminal ทุกที่:

```bash
git clone <repo>
cd maxplus-hub
cargo install --path .
```

จากนั้นรันได้เลยจากทุก directory:

```bash
maxplus-hub
```

> **หมายเหตุ:** `~/.cargo/bin` ต้องอยู่ใน `$PATH` — Rust จะตั้งค่าให้อัตโนมัติเมื่อติดตั้งผ่าน [rustup](https://rustup.rs) ถ้าพิมพ์แล้วไม่เจอ command ให้รัน `source ~/.cargo/env` หรือเปิด terminal ใหม่

### วิธีที่ 2 — รันจาก project directory

```bash
git clone <repo>
cd maxplus-hub
cargo run
```

หรือ build release แล้วรัน binary โดยตรง:

```bash
cargo build --release
./target/release/maxplus-hub
```

### อัปเดต

เมื่อ pull code ใหม่แล้วต้องการอัปเดต binary:

```bash
cd maxplus-hub
git pull
cargo install --path .
```

## การใช้งาน

เมื่อรันครั้งแรก แอปจะผ่านสี่ขั้นตอนตามลำดับ:

### 1. Setup API Key
- พิมพ์ API key รูปแบบ `ccsk-...`
- กด **Enter** เพื่อบันทึก — แอปจะทดสอบ key ทันทีผ่าน `/v1/me`
- ถ้า key ผิด แสดง error ที่ screen เดิม
- กด **Esc** เพื่อออก

### 2. Credit Info
- Layout สองคอลัมน์: กล่อง **Account** (ชื่อ, email, credit รวม, daily free remaining) และกล่อง **API Key** (key name, preview, pool, period, active, used/limit)
- กด **Enter** เพื่อดู model list
- กด **r** เพื่อเปลี่ยน API key (ล้าง key ปัจจุบันแล้วกลับไป Setup screen)
- กด **q** หรือ **Esc** เพื่อออก

### 3. Model List
- เลื่อน: **↑ ↓** หรือ **j k**
- กด **/** เพื่อเปิด filter bar — พิมพ์เพื่อกรอง model ตาม id/display name (case-insensitive)
- ใน filter mode: **↑ ↓** เลื่อน list, **Backspace** ลบตัวอักษร, **Esc** ปิด filter
- Model ที่ใช้ล่าสุด (สูงสุด 5 ตัว) แสดงด้านบนสุดพร้อมเครื่องหมาย **★** — รวมถึงตอนกรองด้วย
- กด **Enter** เพื่อเลือก model
- กด **q** หรือ **Esc** เพื่อออก (เมื่อไม่ได้อยู่ใน filter mode)

### 4. Launch
- กด **c** — เปิด OpenCode TUI (`opencode --standalone`) ใน directory ปัจจุบัน
- กด **d** — เปิด OpenCode Desktop app
- กด **q** หรือ **Esc** — ออกโดยไม่ launch

เมื่อ launch แอปจะ:
1. เขียน API key ไปที่ `~/.config/maxplus-hub/apikey`
2. สร้าง/อัปเดต `opencode.json` ใน directory ปัจจุบันพร้อม MaxPlus provider config
3. Spawn OpenCode แล้วปิดตัวเอง

## opencode.json

maxplus-hub เขียน `opencode.json` ใน directory ที่คุณ launch:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "providers": {
    "maxplus": {
      "name": "MaxPlus",
      "package": "@opencode/ai/providers/openai-compatible",
      "settings": {
        "baseURL": "https://api.maxplus-ai.cc/v1",
        "apiKey": "{file:~/.config/maxplus-hub/apikey}"
      },
      "models": {
        "<model-id>": { "name": "<display-name>" }
      }
    }
  },
  "model": "maxplus/<model-id>"
}
```

> **แนะนำ:** เพิ่ม `opencode.json` เข้า `.gitignore` ของ project เพื่อป้องกันการ commit ข้อมูล config ส่วนตัว

## Stack

| ส่วน | Library |
|---|---|
| TUI | [ratatui](https://ratatui.rs) 0.29 |
| Keyboard input | crossterm 0.28 |
| HTTP client | reqwest 0.12 (async) |
| Async runtime | tokio 1 |
| Config | toml 0.8 |
| Serialization | serde + serde_json |
