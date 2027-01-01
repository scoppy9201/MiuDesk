import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

// GitHub Pages phục vụ trang ở /MiuDesk/.
export default defineConfig({
    base: process.env.MIU_BASE ?? '/MiuDesk/',
    plugins: [vue(), tailwindcss()],
})
