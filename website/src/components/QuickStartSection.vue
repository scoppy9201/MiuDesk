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
    { label: 'Nhúng mèo vào web', href: 'development/web-embedding' },
    { label: 'Thêm hành vi mới', href: 'development/adding-behaviors' },
]
</script>

<template>
    <section class="bg-sky/60">
        <div class="mx-auto grid max-w-7xl items-center gap-12 px-4 py-28 sm:px-6 lg:grid-cols-[1fr_1.25fr]">
            <div>
                <h2 class="text-4xl leading-tight font-extrabold md:text-6xl">Mở lên là mèo có mặt</h2>
                <p class="mt-4 text-lg leading-relaxed text-muted">
                    Tải một tệp chạy, hoặc build bằng Cargo. Mọi tuỳ chỉnh nằm trong một tệp JSON; sửa xong mèo đổi ngay, không cần mở
                    lại.
                </p>
                <ul class="mt-8 flex flex-wrap gap-2">
                    <li v-for="t in topics" :key="t.href">
                        <a :href="`${DOCS}/${t.href}`" class="block rounded-full bg-paper px-4 py-1.5 text-sm font-semibold ring-1 ring-line hover:ring-ink/30">
                            {{ t.label }}
                        </a>
                    </li>
                </ul>
            </div>

            <div class="overflow-hidden rounded-2xl bg-ink text-white shadow-[0_40px_80px_-40px_#1d2a44]">
                <div class="flex items-center gap-1 border-b border-white/10 px-2 pt-2" role="tablist" aria-label="Cách bắt đầu">
                    <button
                        v-for="q in quickstart"
                        :key="q.id"
                        type="button"
                        role="tab"
                        :aria-selected="active === q.id"
                        class="rounded-t-lg px-4 py-2.5 text-sm font-semibold transition"
                        :class="active === q.id ? 'bg-white/10 text-white' : 'text-white/50 hover:text-white'"
                        @click="active = q.id"
                    >
                        {{ q.label }}
                    </button>
                    <button type="button" class="ml-auto px-3 py-2 text-xs font-semibold text-white/60 hover:text-white" @click="copy">
                        {{ copied ? 'Đã chép' : 'Chép' }}
                    </button>
                </div>
                <pre class="min-h-60 overflow-x-auto p-6 font-mono text-[13.5px] leading-relaxed text-[#e8eef8]"><code>{{ tab.code }}</code></pre>
            </div>
        </div>
    </section>
</template>
