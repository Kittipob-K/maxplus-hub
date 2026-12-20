# MaxPlus Hub

TUI (Terminal User Interface) สำหรับจัดการ API key และดู credit บน [MaxPlus AI](https://api.maxplus-ai.cc) พัฒนาด้วย Rust + Ratatui

## Requirements

- Rust 1.75+
- เชื่อมต่ออินเทอร์เน็ตได้ (เรียก api.maxplus-ai.cc)

## ติดตั้งและรัน

```bash
git clone <repo>
cd maxplus-hub
cargo run
```

หรือ build release:

```bash
cargo build --release
./target/release/maxplus-hub
```

## การใช้งาน

เมื่อรันครั้งแรก แอปจะผ่านสามขั้นตอนตามลำดับ:

### 1. Setup API Key
- พิมพ์ API key รูปแบบ `ccsk-...`
- กด **Enter** เพื่อบันทึก — แอปจะทดสอบ key ทันทีผ่าน `/v1/me`
- ถ้า key ผิด แสดง error ที่ screen เดิม
- กด **Esc** เพื่อออก

### 2. Credit Info
- แสดงข้อมูล: user, credit รวม, daily free credit, key name/preview, used/limit (รายวัน), pool, สถานะ active
- กด **Enter** เพื่อดู model list
- กด **q** หรือ **Esc** เพื่อออก

### 3. Model List
- เลื่อน: **↑ ↓** หรือ **j k**
- กด **Enter** เพื่อเลือก model
- กด **q** หรือ **Esc** เพื่อออก

### 4. Confirm
- แสดง model ที่เลือก กดปุ่มใดก็ออกจากแอป

## การเก็บ API Key

Key ถูกบันทึกที่:
```
~/.config/maxplus-hub/config.toml
```

ตัวอย่าง config:
```toml
api_key = "ccsk-..."
```

## Stack

| ส่วน | Library |
|---|---|
| TUI | [ratatui](https://ratatui.rs) 0.29 |
| Keyboard input | crossterm 0.28 |
| HTTP client | reqwest 0.12 (async) |
| Async runtime | tokio 1 |
| Config | toml 0.8 |
| Serialization | serde + serde_json |
