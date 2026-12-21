# WildSurvive 3D Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** เกมเอาชีวิตรอดป่า 3D มือถือ (Rust/Bevy) บิ้ว APK ผ่าน GitHub Actions ระบบครบตามสเปก

**Architecture:** Bevy 0.14.2 lib (`#[bevy_main]`) + `cargo-apk`; โมดูลแยกตามระบบ (world/player/building/animals/ui/textures) คุยกันผ่าน Resource/Component; พื้นผิว PNG ฝังด้วย `include_bytes!`

**Tech Stack:** Rust, Bevy 0.14.2, image 0.25 (png), cargo-apk, GitHub Actions + Android NDK 26 + JDK 17

**Spec:** docs/superpowers/specs/2026-12-21-forest-survival-3d-design.md

## Global Constraints
- มือถือ Android ก่อนอย่างเดียว, APK debug ติดตั้งตรงได้
- ไม่ใช่บล็อก voxel: พื้นเรียบโค้ง + ทรงเรียบ
- ห้ามใส่ token/secret ในไฟล์ใด ๆ ของ repo
- บิ้วครั้งแรกบน Actions เท่านั้น (เครื่องนี้ไม่มี cargo)

## Review Focus
- กระเป๋าเกินน้ำหนักต้องวิ่งช้าและแสดงพิกัดถูก
- ขาดน้ำ/อาหารจนเกลี้ยงต้องเลือดลดและเกมโอเวอร์ได้
- วางผนังต้องชนตัวผู้เล่น เดินทะลุประตูได้
- สัตว์ตายต้องเกิดใหม่ พืชต้องคืนสภาพ
- ปุ่มบนจอต้องไม่แย่งวงจอยสติ๊ก/ลากหมุนกล้อง

---

### Task 1: โครงโปรเจกต์ + พื้นผิว + Actions
**Files:** Cargo.toml, .github/workflows/build-apk.yml, assets/textures/*.png, tools/gen_textures.py, src/lib.rs (ว่างแบบคอมไพล์ผ่าน)
- [ ] สร้าง textures ด้วย PIL ตามสเปกพื้นผิวแยกโฟลเดอร์
- [ ] เขียน Cargo.toml: lib cdylib+staticlib, metadata android (package org.wildsurvive.game), bevy 0.14.2, image png
- [ ] Workflow: checkout, rust-cache, setup-java 17, setup-android (NDK 26.1, platform 34), cargo install cargo-apk, `cargo apk build --lib`, upload-artifact APK
- [ ] Commit

### Task 2: โลก + สภาพแวดล้อม
**Files:** src/textures.rs, src/world.rs
- Produces: `terrain_height(x,z)`, `SharedAssets`, `Colliders`, `Rng`, `WarmthPoints`, components TreePart/RockPart/BushPlant/Berry/Mushroom/Stump; ระบบ regrow + berry regrow + update_environment (แดด/ฝน/หมอก/วัน)
- [ ] terrain mesh 120m subdiv displaced + smooth normals + UV repeat
- [ ] scatter ต้นไม้ หิน พุ่ม เห็ด หญ้า บ่อน้ำ + collider วงกลม
- [ ] Commit

### Task 3: ผู้เล่น + ของ + เอาชีวิตรอด
**Files:** src/player.rs
- Produces: `ItemId`, `Inventory`, `Equipment`, `RecipeId`/`recipes()`/`craft()`, `Stats`, `PlayerState`, `Actions`, `Message`, `damage_player()`, `eat_best()`, `use_bandage()`
- [ ] FPS: จอยซ้าย ลากขวาหมุน WASD/space/E/F สำรอง กระโดด แรงโน้มถ่วง ชนกำแพง/ต้นไม้
- [ ] หิว/น้ำ/พลังงานลด เวียนเลือด กิน ดื่มที่บ่อ ใช้ของ
- [ ] โจมตีสัตว์/ตัดไม้/ขุดหิน/เก็บของตามระยะ+ทิศ อาวุธลดความทนทาน
- [ ] Commit

### Task 4: สร้างบ้าน + สัตว์/นิเวศ
**Files:** src/building.rs, src/animals.rs
- Produces: `BuildPiece` + `place_piece()` + `clear_structures()`, `Animal`/`Wing` + AI
- [ ] วาง 6 ชิ้นส่วนบนกริด เสียของ ชนกำแพง กองไฟแสงกระพริบ+ปรุงอาหาร
- [ ] สัตว์ 4 ชนิด AI เดิน หนี จู่โจม ตาย-เกิดใหม่ นกบินวนกระพือปีก
- [ ] Commit

### Task 5: UI หลายหน้า
**Files:** src/ui.rs, src/lib.rs
- Produces: `GameScreen` (Menu/Playing/Paused/GameOver + Panel), `Cmd`, HUD อัปเดต, แผง Bag/Build/Craft/Help สร้างใหม่ทุกครั้งที่เปิด, ปุ่มสัมผัส, reset เกม
- [ ] เมนูหลักเริ่มเกม HUD สถิติ+ข้อความ แผงต่าง ๆ หยุดเกม เกมโอเวอร์ รีสตาร์ท
- [ ] Commit

### Task 6: Push + บิ้ว APK บน Actions
- [ ] สร้าง repo GitHub (ใช้ token ผู้ใช้ผ่าน env เท่านั้น ห้ามเขียนลงไฟล์/remote ค้างไว้)
- [ ] push, dispatch workflow, เฝ้าผล แก้ error คอมไพล์จน APK ขึ้น artifact
- [ ] โหลด APK มาตรวจและวางใน Download ของเครื่องพร้อม SHA-256

## Self-review
สเปกครบทุกข้อใน Task 2–5; Task 6 คือทางส่งมอบ APK จริง. ชื่อ/type ในแต่ละ Task ใช้ตรงกันทั้งแผน
