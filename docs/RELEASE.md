# Rilis CertiForge untuk Windows

## Kunci updater

CertiForge memakai Tauri untuk memverifikasi tanda tangan minisign dan versi yang tercantum pada tanda tangan. Verifikasi updater berbeda dari Authenticode pada installer Windows. Installer beta masih dapat menampilkan peringatan Windows karena belum memakai sertifikat Authenticode. [Dokumentasi updater Tauri](https://v2.tauri.app/plugin/updater/)

Buat kunci lewat `tauri signer generate`. Simpan kunci publik di konfigurasi Tauri. Simpan kunci privat dan kata sandinya sebagai `TAURI_SIGNING_PRIVATE_KEY` dan `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` di environment GitHub `release`. Simpan salinan cadangan terenkripsi di luar repositori. Jika kunci hilang, pengguna harus mengunduh installer baru secara manual.

## Menyiapkan prerelease

1. Samakan versi di `Cargo.toml`, `Cargo.lock`, manifest crate, `package.json`, dan konfigurasi Tauri. Tambahkan catatan di `docs/releases/vVERSI.md`.
2. Jalankan `pnpm check`, `pnpm test`, `pnpm e2e`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo nextest run --locked --workspace`, `cargo deny --locked check`, dan `cargo audit --deny unsound`.
3. Push commit dan tag beta. GitHub Actions membangun installer dan menjalankan uji instalasi, ekspor, serta uninstall di VM Windows terpisah. Installer pada tahap ini belum menerima tanda tangan updater.
4. Reviewer membuka run GitHub Actions dan meninjau hasil pengujian serta commit yang ditandai. Klik **Review deployments**, pilih environment **release**, lalu **Approve and deploy** jika siap. [Dokumentasi review GitHub](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/reviewing-deployments)
5. Workflow menandatangani installer beserta nomor versinya dan menguji pembaruan dari build awal yang khusus untuk pengujian. Build awal memakai server lokal pada VM dan hanya tersimpan sebagai artefak CI. Workflow memublikasikan installer, manifest, checksum, dan attestasi melalui draft setelah pengujian lulus. Tag bergulir `beta` menyajikan `latest-beta.json`, dan URL installer mengarah ke tag versi yang sama dengan manifest.
6. Unduh aset yang terbit. Cocokkan SHA-256 dengan `SHA256SUMS.txt`, jalankan `gh attestation verify <file> --repo nabilrizal/certiforge` pada installer, ZIP CLI, dan manifest rilis, lalu cek bahwa salinan manifest di kanal beta identik.

## Skenario yang diverifikasi sebelum rilis

- Instal dan uninstall per pengguna. Uji pilihan bahasa NSIS, operasi offline dengan WebView2 terpasang, serta ekspor PDF individu, PDF gabungan, ZIP, dan CSV.
- Periksa pembaruan secara manual dari beranda. Gunakan build beta dengan updater untuk menguji versi lebih baru. Uji penolakan paket yang berubah, versi yang dilabeli ulang, dan versi yang tidak lebih baru. Putuskan jaringan dan pastikan proyek tetap dapat dibuka.
- Uji kompatibilitas proyek lama, DPI 125% dan 150%, instalasi Windows 10 22H2 dan Windows 11, keyboard, NVDA, serta cetak A4/F4 sesuai matriks uji rilis. Cantumkan pengujian yang belum tersedia di catatan rilis.

Pengguna `v0.3.0-beta.1` memasang beta.2 dengan mengunduh installer dari halaman rilis. Menu pembaruan tersedia mulai beta.2 dan hanya menghubungi GitHub ketika diminta. Kanal stabil direncanakan memakai manifest terpisah saat v1.0.
