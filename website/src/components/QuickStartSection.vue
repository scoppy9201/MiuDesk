<script setup lang="ts">
import { computed, ref } from 'vue'
import { DOCS, quickstart } from '../data/content'

const active = ref(quickstart[0].id)
const tab = computed(() => quickstart.find((q) => q.id === active.value)!)
const copied = ref(false)

async function copy() {
    await navigator.clipboard.writeText(tab.value.code)
    copied.value = true
    setTimeout(() => (copied.value = false), 1500)
}
const topics = [
    { label: 'Cài đặt', href: 'guide/installation' },
    { label: 'Sử dụng hằng ngày', href: 'guide/usage' },
    { label: 'Build từ mã nguồn', href: 'development/building' },
    { label: 'Nhúng vào trang web', href: 'development/web-embedding' },
    { label: 'Thêm hành vi mới', href: 'development/adding-behaviors' },
    { label: 'Đóng gói và phát hành', href: 'development/packaging' },
]
</script>

<template>
    <section class="mx-auto grid max-w-7xl items-center gap-12 px-6 py-24 lg:grid-cols-[1fr_1.2fr]">
        <div>
            <p class="text-sm font-semibold text-ginger-deep">Bắt đầu</p>
            <h2 class="mt-2 text-3xl font-extrabold tracking-tight md:text-5xl">Một lần mở, mèo có mặt.</h2>
            <p class="mt-4 text-lg text-muted">
                Không cần cài đặt rườm rà. Tải tệp chạy, hoặc build bằng Cargo. Mọi tùy chỉnh nằm trong một tệp JSON, sửa là mèo
                đổi ngay.
            </p>
            <div class="mt-8 flex flex-wrap gap-2">
                <a
                    v-for="t in topics"
                    :key="t.href"
                    :href="`${DOCS}/${t.href}`"
                    class="rounded-full bg-paper px-3.5 py-1.5 text-sm ring-1 ring-line hover:ring-ink/30"
                >
                    {{ t.label }}
                </a>
            </div>
        </div>

        <div class="overflow-hidden rounded-3xl bg-ink text-cream shadow-[0_40px_80px_-40px_#2b1e16aa]">
            <div class="flex items-center gap-1 border-b border-cream/10 px-3 pt-3" role="tablist">
                <button
                    v-for="q in quickstart"
                    :key="q.id"
                    type="button"
                    role="tab"
                    :aria-selected="active === q.id"
                    class="rounded-t-lg px-4 py-2 text-sm font-semibold transition"
                    :class="active === q.id ? 'bg-cream/10 text-cream' : 'text-cream/50 hover:text-cream'"
                    @click="active = q.id"
                >
                    {{ q.label }}
                </button>
                <button type="button" class="ml-auto px-3 py-2 text-xs font-semibold text-cream/60 hover:text-cream" @click="copy">
                    {{ copied ? 'Đã chép' : 'Sao chép' }}
                </button>
            </div>
            <pre class="min-h-56 overflow-x-auto p-6 font-mono text-sm leading-relaxed text-cream/90"><code>{{ tab.code }}</code></pre>
        </div>
    </section>
</template>
