<script setup lang="ts">
import { DOCS, RELEASES, REPO } from '../data/content'
</script>

<template>
    <section id="download" class="px-6">
        <div class="mx-auto max-w-7xl rounded-[2rem] bg-ink px-8 py-16 text-cream md:px-14">
            <div class="grid gap-10 md:grid-cols-[1.3fr_1fr] md:items-end">
                <div>
                    <h2 class="text-3xl font-extrabold tracking-tight md:text-4xl">Đón mèo về máy.</h2>
                    <p class="mt-4 max-w-lg text-cream/70">Windows 10 hoặc 11, 64-bit. Tải về, mở lên là mèo xuất hiện; biểu tượng ở khay hệ thống để tạm ẩn hoặc thoát.</p>
                </div>
                <div class="flex flex-wrap gap-3 md:justify-end">
                    <a :href="RELEASES" class="rounded-full bg-ginger px-6 py-3 font-semibold text-ink hover:bg-[#f5a35c]">Tải bản mới nhất</a>
                    <a :href="`${DOCS}/development/building`" class="rounded-full px-6 py-3 font-semibold ring-1 ring-cream/25 hover:bg-cream/10">Tự build từ mã nguồn</a>
                </div>
            </div>
            <pre class="mt-12 overflow-x-auto rounded-2xl bg-black/30 p-5 font-mono text-sm text-cream/85"><code>git clone {{ REPO }}.git
cd MiuDesk
cargo run --release -p miudesk</code></pre>
        </div>
    </section>
</template>
