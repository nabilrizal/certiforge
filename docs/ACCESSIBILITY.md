# Aksesibilitas CertiForge

- Gunakan Tab dan Shift+Tab untuk berpindah fokus, lalu Enter atau Spasi untuk menjalankan tombol. Pada kanvas, gunakan tombol panah untuk menggeser bidang atau ubah nilai melalui panel properti.
- Dialog konfirmasi dan progres membatasi fokus ke kontrol dialog. Saat ekspor berjalan, gunakan tombol Batalkan untuk menghentikan pekerjaan dengan aman. Dialog progres tidak ditutup oleh Escape.
- Status baris dan hasil ekspor menampilkan teks. CertiForge mengikuti preferensi pengurangan gerak pada sistem.
- Bahasa dokumen mengikuti pilihan ID atau EN di beranda.

## Pengujian

Jalankan `pnpm exec playwright install chromium --only-shell` dan `pnpm e2e -- a11y.spec.ts`. Pengujian menjalankan axe-core dengan tag WCAG 2.0, 2.1, dan 2.2 level A dan AA pada beranda, empat langkah wizard, serta dialog progres. Pengujian juga memeriksa fokus yang terlihat, navigasi dialog melalui keyboard, pengurangan gerak, dan ukuran tombol beranda. Audit otomatis ini melengkapi pengujian manual. Pembaca layar NVDA dan reflow semua panel pada zoom 200% belum diverifikasi.
