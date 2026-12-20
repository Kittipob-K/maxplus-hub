# Development Status

## ✅ เสร็จแล้ว (Phase 1 + Phase 2)

### Config (`src/config.rs`)
- [x] `Config` struct: `api_key`, `selected_model`, `recent_models` (max 5, MRU order) พร้อม serde serialize/deserialize
- [x] โหลด config จาก `~/.config/maxplus-hub/config.toml`
- [x] สร้าง directory อัตโนมัติถ้ายังไม่มี
- [x] บันทึก config กลับไฟล์
- [x] `selected_model: Option<String>` — persist model ที่เลือกไว้

### API Client (`src/api.rs`)
- [x] สร้าง `reqwest::Client` พร้อม Bearer auth header (sensitive)
- [x] `fetch_me(api_key)` — GET `/v1/me` → struct `Me` (user, credit, daily free, key info)
- [x] `fetch_models(api_key)` — GET `/v1/models` → `Vec<Model>`
- [x] `ApiError` enum: `Unauthorized`, `ServerError(u16)`, `NetworkError`, `Timeout` พร้อม user-facing messages
- [x] Silent retry once สำหรับ Timeout / 5xx; Unauthorized / NetworkError fail ทันที
- [x] Request timeout 15s, connect timeout 10s

### UI Screens (`src/ui.rs`)
- [x] **SetupKey screen** — input field พิมพ์ API key, แสดง error inline
- [x] **Credit screen** — two-column layout: กล่อง **Account** (name, email, credit_usd, daily free remaining) และกล่อง **API Key** (name, preview, pool, period, active, used/limit); **r** = reset key กลับไป Setup screen
- [x] **Models screen** — scrollable list พร้อม highlight, navigate ด้วย j/k/arrows; **/** = filter bar กรองตาม id/display name (case-insensitive); recent models (สูงสุด 5) แสดงบนสุดพร้อม **★** marker
- [x] **Launch screen (Confirm)** — แสดง model ที่เลือก; **c** = CLI TUI, **d** = Desktop app, **q** = quit without launching; แสดง error inline

### OpenCode Integration (`src/opencode.rs`)
- [x] `write_apikey_file()` — เขียน raw key ไปที่ `~/.config/maxplus-hub/apikey`
- [x] `write_project_config()` — merge/สร้าง `opencode.json` ใน cwd พร้อม `providers.maxplus` (openai-compatible, `{file:...}` apiKey) และ root `model`
- [x] `launch()` — CLI: `opencode --standalone <cwd>`; Desktop: `open -a "OpenCode"` (macOS) / `opencode-desktop` (อื่นๆ)

### Event Loop (`src/main.rs`)
- [x] ตรวจสอบ key ใน config ก่อนเปิด — ถ้ามีแล้ว ข้ามไป Credit screen
- [x] Fetch `/v1/me` หลัง save key ใหม่ (validate ทันที)
- [x] Block-on async calls ผ่าน `tokio::runtime::Runtime`
- [x] State mutation ทั้งหมดอยู่ใน main loop
- [x] `perform_launch()` — เขียน opencode.json + spawn target + restore terminal + exit

---

## 🚧 กำลังพัฒนา / Backlog

### Phase 3 — UX Improvements
- [x] ปุ่ม **F5** refresh credit ที่ Credit screen โดยไม่ต้องออกและเข้าใหม่
- [x] แสดง progress spinner ระหว่าง API loading (แทน "Loading…" text)
- [ ] Responsive layout — ปรับ panel ตาม terminal width/height
- [ ] แสดง daily free credit reset time ใน Credit screen

### Phase 3 — Key Management
- [x] เปลี่ยน API key (ลบของเก่า, ใส่ใหม่) จากใน app — กด **r** ที่ Credit screen
- [ ] รองรับหลาย profile / หลาย key
- [ ] Mask/unmask key ด้วย toggle ใน input field (Ctrl+H)

### Phase 3 — Error Handling
- [x] แยก error type: Unauthorized / NetworkError / ServerError(5xx) / Timeout
- [x] User-facing messages ชัดเจนตาม error type
- [x] Retry อัตโนมัติ 1 ครั้งเมื่อ timeout หรือ 5xx

---

## โครงสร้างไฟล์

```
src/
├── main.rs      event loop หลัก + orchestration + launch flow
├── config.rs    อ่าน/เขียน ~/.config/maxplus-hub/config.toml
├── api.rs       HTTP client + struct ของ MaxPlus API responses
├── opencode.rs  เขียน opencode.json + spawn OpenCode (CLI/Desktop)
└── ui.rs        TUI screens, widgets, input handler
docs/
├── DEVELOPMENT.md   (ไฟล์นี้)
└── adr/
    ├── 0001-stack-choice.md
    └── 0002-opencode-launch.md
```

---

## การรัน local

```bash
cargo run          # dev build
cargo build --release  # production binary
```

Binary อยู่ที่ `target/release/maxplus-hub`
