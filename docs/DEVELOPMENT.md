# Development Status

## ✅ เสร็จแล้ว (Phase 1)

### Config (`src/config.rs`)
- [x] โครงสร้าง `Config` พร้อม serde serialize/deserialize
- [x] โหลด config จาก `~/.config/maxplus-hub/config.toml`
- [x] สร้าง directory อัตโนมัติถ้ายังไม่มี
- [x] บันทึก config กลับไฟล์

### API Client (`src/api.rs`)
- [x] สร้าง `reqwest::Client` พร้อม Bearer auth header (sensitive)
- [x] `fetch_me(api_key)` — GET `/v1/me` → struct `Me` (user, credit, daily free, key info)
- [x] `fetch_models(api_key)` — GET `/v1/models` → `Vec<Model>`
- [x] Error handling เมื่อ HTTP status ไม่ใช่ 2xx

### UI Screens (`src/ui.rs`)
- [x] **SetupKey screen** — input field พิมพ์ API key, แสดง error inline
- [x] **Credit screen** — summary card: user, credit_usd, daily free remaining, key name/preview, limit_used_usd / limit_usd (daily), pool, active status
- [x] **Models screen** — scrollable list พร้อม highlight, navigate ด้วย j/k/arrows
- [x] **Confirm screen** — แสดง model ที่เลือก แล้ว quit

### Event Loop (`src/main.rs`)
- [x] ตรวจสอบ key ใน config ก่อนเปิด — ถ้ามีแล้ว ข้ามไป Credit screen
- [x] Fetch `/v1/me` หลัง save key ใหม่ (validate ทันที)
- [x] Block-on async calls ผ่าน `tokio::runtime::Runtime`
- [x] State mutation ทั้งหมดอยู่ใน main loop

---

## 🚧 กำลังพัฒนา / Backlog

### Phase 2 — Chat Interface
- [ ] Chat screen: input box + message history pane
- [ ] เรียก `POST /v1/chat/completions` พร้อม streaming (SSE)
- [ ] แสดง token ที่ไหลเข้ามา realtime ใน TUI
- [ ] บันทึก model ที่เลือกลง config เพื่อใช้ใน session ถัดไป

### Phase 2 — UX Improvements
- [ ] ปุ่ม **r** refresh credit ที่ Credit screen โดยไม่ต้องออกและเข้าใหม่
- [ ] แสดง progress spinner ระหว่าง API loading (แทน "Loading…" text)
- [ ] Responsive layout — ปรับ panel ตาม terminal width/height
- [ ] แสดง daily free credit reset time ใน Credit screen

### Phase 3 — Key Management
- [ ] เปลี่ยน API key (ลบของเก่า, ใส่ใหม่) จากใน app
- [ ] รองรับหลาย profile / หลาย key
- [ ] Mask/unmask key ด้วย toggle ใน input field (Ctrl+H)

### Phase 3 — Error Handling
- [ ] แยก error screen กรณี network unreachable vs. 401 Unauthorized vs. 5xx
- [ ] Retry อัตโนมัติ 1 ครั้งเมื่อ timeout

---

## โครงสร้างไฟล์

```
src/
├── main.rs      event loop หลัก + orchestration
├── config.rs    อ่าน/เขียน ~/.config/maxplus-hub/config.toml
├── api.rs       HTTP client + struct ของ MaxPlus API responses
└── ui.rs        TUI screens, widgets, input handler
docs/
├── DEVELOPMENT.md   (ไฟล์นี้)
└── adr/
    └── 0001-stack-choice.md
```

---

## การรัน local

```bash
cargo run          # dev build
cargo build --release  # production binary
```

Binary อยู่ที่ `target/release/maxplus-hub`
