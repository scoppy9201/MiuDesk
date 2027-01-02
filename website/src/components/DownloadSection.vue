<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { DOCS, RELEASES, REPO } from '../data/content'
import { petName } from '../composables/usePet'
</script>

<template>
    <section id="download" class="mx-auto max-w-7xl scroll-mt-16 px-4 sm:px-6">
        <div class="relative grid items-center gap-8 overflow-hidden rounded-xl border border-line bg-paper p-8 md:grid-cols-[1fr_auto] md:p-12">
            <div class="max-w-xl">
                <h2 class="text-3xl md:text-[2.75rem]">Đón bạn nhỏ về máy</h2>
                <p class="mt-3 text-[17px] leading-relaxed text-muted">
                    Windows 10 hoặc 11, 64-bit. Giải nén, mở miudesk.exe là bạn nhỏ xuất hiện; biểu tượng ở khay hệ thống để tạm ẩn, tắt tiếng hoặc mở cài đặt.
                </p>
                <div class="mt-6 flex flex-wrap gap-2">
                    <a :href="RELEASES" class="rounded-md bg-ginger px-5 py-2.5 text-sm font-semibold text-on-accent hover:brightness-105">Tải bản mới nhất</a>
                    <a :href="`${DOCS}/development/building`" class="rounded-md border border-line bg-sky px-5 py-2.5 text-sm font-semibold hover:bg-paper">Tự build từ mã nguồn</a>
                    <a :href="REPO" class="rounded-md px-4 py-2.5 text-sm text-ginger-deep hover:bg-ink/5">Gắn sao trên GitHub</a>
                </div>
            </div>
            <div class="hidden justify-self-end md:block" aria-hidden="true">
                <CatPortrait :name="petName.trim() || 'Miu'" :kind="4" :size="1.3" />
            </div>
        </div>
    </section>
</template>
