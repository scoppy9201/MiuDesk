import { copyFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig, type Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

// GitHub Pages không có định tuyến phía máy chủ: 404.html là bản sao index.html
// để đường dẫn /docs/... mở thẳng vẫn chạy.
function spaFallback(): Plugin {
    return {
        name: 'spa-fallback',
        apply: 'build',
        closeBundle() {
            const out = resolve(__dirname, 'dist')
            copyFileSync(resolve(out, 'index.html'), resolve(out, '404.html'))
        },
    }
}

// GitHub Pages phục vụ trang ở /MiuDesk/. Tài liệu đọc từ ../docs.
export default defineConfig({
    base: process.env.MIU_BASE ?? '/MiuDesk/',
    plugins: [vue(), tailwindcss(), spaFallback()],
    server: { fs: { allow: ['..'] } },
})
