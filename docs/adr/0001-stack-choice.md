# ADR 0001: Stack Selection

**Date:** 2026-12-20  
**Status:** Accepted

## Context

ต้องการ TUI app บน terminal สำหรับจัดการ MaxPlus AI API key, ดู credit และเลือก model  
รันบน macOS (darwin), พัฒนาด้วย Rust

## Decisions

| ด้าน | ตัวเลือกที่เลือก | เหตุผล |
|---|---|---|
| ภาษา | Rust | type-safe, binary เดี่ยว, เหมาะกับ TUI |
| TUI library | ratatui 0.29 | ecosystem ใหญ่ที่สุดใน Rust ปี 2026, มี widget ครบ |
| Terminal backend | crossterm 0.28 | cross-platform, คู่กับ ratatui โดย default |
| HTTP client | reqwest 0.12 (async) | de facto standard, รองรับ JSON + streaming |
| Async runtime | tokio 1 | จำเป็นสำหรับ reqwest async, เป็น standard |
| Config format | TOML | อ่านง่าย, `toml` crate ผสาน serde ได้ตรง |
| Config path | `~/.config/maxplus-hub/config.toml` | XDG Base Directory standard |
| Error handling | `anyhow` | propagation ง่ายสำหรับ binary crate |

## Consequences

- Event loop ใน main ต้อง block-on async calls ด้วย `rt.block_on(...)` เพราะ ratatui render loop ไม่ใช่ async context — ยอมรับได้ใน Phase 1 เพราะ calls ที่รอสั้น
- เมื่อเพิ่ม streaming chat ใน Phase 2 อาจต้องแยก async task และส่งผลกลับผ่าน channel (tokio::sync::mpsc)
