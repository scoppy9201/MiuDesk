<script setup lang="ts">
import { computed, ref } from 'vue'
import SectionHead from './SectionHead.vue'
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
    { label: 'Tệp cấu hình', href: 'guide/configuration' },
    { label: 'Build từ mã nguồn', href: 'development/building' },
    { label: 'Nhúng nhân vật vào web', href: 'development/web-embedding' },
]
</script>

<template>
    <section class="mx-auto grid max-w-7xl items-start gap-10 px-4 py-24 sm:px-6 lg:grid-cols-[1fr_1.3fr]">
        <div>
            <SectionHead title="Mở lên là có bạn ngay" body="Tải về giải nén là chạy, hoặc build bằng Cargo. Chọn nhân vật và tự tạo trong cửa sổ cài đặt; ai thích sửa tay thì mọi tuỳ chỉnh nằm trong một tệp JSON." />
            <ul class="mt-6 divide-y divide-line overflow-hidden rounded-lg border border-line bg-paper">
                <li v-for="t in topics" :key="t.href">
                    <a :href="`${DOCS}/${t.href}`" class="flex items-center justify-between px-4 py-2.5 text-sm hover:bg-sky">
                        {{ t.label }}<span class="text-muted" aria-hidden="true">›</span>
                    </a>
                </li>
            </ul>
        </div>

        <div class="overflow-hidden rounded-xl border border-line bg-[var(--c-code)] text-white">
            <div class="flex items-center gap-1 border-b border-white/10 px-2 py-1.5" role="tablist" aria-label="Cách bắt đầu">
                <button
                    v-for="q in quickstart"
                    :key="q.id"
                    type="button"
                    role="tab"
                    :aria-selected="active === q.id"
                    class="rounded-md px-3 py-1.5 text-[13px]"
                    :class="active === q.id ? 'bg-white/10 text-white' : 'text-white/55 hover:bg-white/5 hover:text-white'"
                    @click="active = q.id"
                >
                    {{ q.label }}
                </button>
                <button type="button" class="ml-auto rounded-md px-3 py-1.5 text-xs text-white/60 hover:bg-white/5 hover:text-white" @click="copy">
                    {{ copied ? 'Đã chép' : 'Chép' }}
                </button>
            </div>
            <pre class="min-h-64 overflow-x-auto p-5 font-mono text-[13px] leading-relaxed text-[#f0f0f0]"><code>{{ tab.code }}</code></pre>
        </div>
    </section>
</template>
