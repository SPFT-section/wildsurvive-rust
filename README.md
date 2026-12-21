# WildSurvive 3D 🌲

เกมเอาชีวิตรอดในป่า 3D (Rust + Bevy) สำหรับมือถือ Android — บิ้ว APK ผ่าน GitHub Actions

- โลก 3D พื้นเรียบโค้ง (ไม่ใช่บล็อก voxel) ต้นไม้/หิน/สัตว์ทรงเรียบ แสงแดด ฝน หมอก กลางวัน/กลางคืน
- ระบบ: กระเป๋า+น้ำหนัก, สารอาหาร (เลือด/หิว/น้ำ/พลังงาน), สร้างบ้าน (ฐาน/ผนัง/หลังคา/ประตู/รั้ว/กองไฟ), นิเวศสัตว์+พืชเกิดใหม่, อุปกรณ์ (มีด/ขวาน/หอก/เกราะ/เป้/คบไฟ ความทนทาน)
- พื้นผิว PNG แยกใน `assets/textures/` (สร้างด้วย `python3 tools/gen_textures.py`) ฝังในเกมตอน build
- ควบคุมมือถือ: จอยสติ๊กซ้าย + ลากขวาหมุนกล้อง + ปุ่มสัมผัส / เดสก์ท็อป: WASD + Space + E + F

## Build APK (GitHub Actions)
push ขึ้น `main` หรือกด Run workflow `Build APK` → ดาวน์โหลด artifact `wildsurvive-apk`

## Build เอง (ต้องมี Rust + Android NDK + JDK 17)
```bash
cargo install cargo-apk
cargo apk build --lib --release
```
APK อยู่ที่ `target/android-artifacts/release/apk/` — เป็น debug-signed ติดตั้งตรงเครื่องได้

> ห้าม commit token/secret ลง repo เด็ดขาด
