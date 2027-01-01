# Website

- Vite + Vue 3 + Tailwind 4, TypeScript strict, cùng bộ công cụ với ZEXA. Nội dung tiếng Việt đặt trong `website/src/data/content.ts`.
- Chú mèo trên trang là `miu-wasm` thật; build bằng `scripts/build-wasm.sh` trước `npm run dev`. Không thay bằng ảnh động.
- Đường dẫn tài nguyên dùng `import.meta.env.BASE_URL` vì trang chạy dưới `/MiuDesk/` trên GitHub Pages.
- Tôn trọng `prefers-reduced-motion`; canvas mèo luôn `pointer-events: none`.
