<script setup lang="ts">
import { REPO } from '../data/content'
</script>

<template>
    <footer class="border-t border-line">
        <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-6 py-10 text-sm text-muted">
            <p>MiuDesk · Mã nguồn theo giấy phép MIT hoặc Apache 2.0</p>
            <div class="flex gap-5">
                <a :href="`${REPO}/blob/main/CHANGELOG.md`" class="hover:text-ink">Nhật ký thay đổi</a>
                <a :href="`${REPO}/blob/main/CONTRIBUTING.md`" class="hover:text-ink">Đóng góp</a>
                <a :href="`${REPO}/issues`" class="hover:text-ink">Báo lỗi</a>
            </div>
        </div>
    </footer>
</template>
