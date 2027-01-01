<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { findPage, groups, pageHref, pages, render } from '../lib/docs'
import { REPO } from '../data/content'

const props = defineProps<{ path: string }>()

const current = computed(() => {
    const [, group, slug] = props.path.split('/')
    return findPage(group ?? '', slug ?? '') ?? (group || slug ? undefined : pages[0])
})
const rendered = computed(() => (current.value ? render(current.value) : undefined))

const query = ref('')
const nav = computed(() =>
    groups.map((g) => ({
        ...g,
        items: pages.filter(
            (p) =>
                p.group === g.id &&
                (!query.value || (p.title + ' ' + p.body).toLowerCase().includes(query.value.toLowerCase())),
        ),
    })),
)

const flat = computed(() => groups.flatMap((g) => pages.filter((p) => p.group === g.id)))
const index = computed(() => flat.value.findIndex((p) => p === current.value))
const prev = computed(() => flat.value[index.value - 1])
const next = computed(() => flat.value[index.value + 1])
const groupLabel = computed(() => groups.find((g) => g.id === current.value?.group)?.label)

const menuOpen = ref(false)
const active = ref('')
let observer: IntersectionObserver | undefined

function watchHeadings() {
    observer?.disconnect()
    observer = new IntersectionObserver(
        (entries) => {
            const hit = entries.find((e) => e.isIntersecting)
            if (hit) active.value = hit.target.id
        },
        { rootMargin: '-80px 0px -70% 0px' },
    )
    document.querySelectorAll('.doc-body h2, .doc-body h3').forEach((h) => observer!.observe(h))
}

watch(current, (p) => {
    menuOpen.value = false
    document.title = p ? `${p.title} – Tài liệu MiuDesk` : 'Không tìm thấy – MiuDesk'
    requestAnimationFrame(watchHeadings)
}, { immediate: true })
// Nút "Chép" trong khung mã.
async function onBodyClick(e: MouseEvent) {
    const btn = (e.target as HTMLElement).closest('[data-copy]') as HTMLButtonElement | null
    if (!btn) return
    const code = btn.closest('.code-block')?.querySelector('code')?.textContent ?? ''
    await navigator.clipboard.writeText(code)
    btn.textContent = 'Đã chép'
    setTimeout(() => (btn.textContent = 'Chép'), 1500)
}

onMounted(watchHeadings)
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
    <div class="mx-auto flex max-w-7xl gap-10 px-6">
        <aside
            class="fixed inset-x-0 top-16 bottom-0 z-30 overflow-y-auto bg-cream px-6 py-8 lg:sticky lg:block lg:w-60 lg:shrink-0 lg:self-start lg:px-0 lg:h-[calc(100vh-4rem)]"
            :class="menuOpen ? 'block' : 'hidden'"
        >
            <label class="relative block">
                <span class="sr-only">Tìm trong tài liệu</span>
                <input
                    v-model="query"
                    type="search"
                    placeholder="Tìm trong tài liệu…"
                    class="w-full rounded-md border border-line border-b-muted/60 bg-paper px-3 py-1.5 text-[13px] outline-none placeholder:text-muted focus:border-b-2 focus:border-b-ginger"
                />
            </label>
            <nav class="mt-5 space-y-5 text-[13px]">
                <div v-for="g in nav" :key="g.id">
                    <p class="mb-1 px-3 text-xs font-semibold text-muted">{{ g.label }}</p>
                    <ul class="space-y-0.5">
                        <li v-for="p in g.items" :key="p.slug">
                            <a
                                :href="pageHref(p)"
                                class="relative block rounded-md px-3 py-1.5"
                                :class="p === current ? 'bg-ink/[0.06] font-semibold text-ink' : 'text-muted hover:bg-ink/[0.04] hover:text-ink'"
                            >
                                <span v-if="p === current" class="absolute top-1/2 left-0 h-4 w-[3px] -translate-y-1/2 rounded-full bg-ginger" />
                                {{ p.title }}
                            </a>
                        </li>
                        <li v-if="!g.items.length" class="px-3 py-1.5 text-muted">Không có kết quả</li>
                    </ul>
                </div>
            </nav>
        </aside>

        <main class="min-w-0 flex-1 py-10">
            <button
                class="mb-6 rounded-md border border-line bg-paper px-3 py-1.5 text-[13px] lg:hidden"
                @click="menuOpen = !menuOpen"
            >
                {{ menuOpen ? 'Đóng mục lục' : 'Mục lục tài liệu' }}
            </button>

            <template v-if="current && rendered">
                <nav class="flex items-center gap-2 text-sm text-muted" aria-label="Vị trí">
                    <a :href="pageHref(pages[0])" class="hover:text-ink">Tài liệu</a>
                    <span aria-hidden="true">/</span>
                    <span>{{ groupLabel }}</span>
                    <span aria-hidden="true">/</span>
                    <span class="text-ink">{{ current.title }}</span>
                </nav>
                <article class="doc-body prose prose-stone mt-4 max-w-[46rem]" @click="onBodyClick" v-html="rendered.html" />

                <div class="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-line pt-6 text-sm">
                    <a
                        :href="`${REPO}/edit/main/docs/${current.group}/${current.slug}.md`"
                        target="_blank"
                        rel="noopener"
                        class="text-muted hover:text-ink"
                    >
                        Sửa trang này trên GitHub
                    </a>
                    <a
                        :href="`${REPO}/issues/new?title=${encodeURIComponent('Tài liệu: ' + current.title)}`"
                        target="_blank"
                        rel="noopener"
                        class="text-muted hover:text-ink"
                    >
                        Báo lỗi trang này
                    </a>
                </div>
                <div class="mt-6 grid gap-4 sm:grid-cols-2">
                    <a v-if="prev" :href="pageHref(prev)" class="rounded-lg border border-line bg-paper p-4 hover:bg-sky">
                        <span class="text-xs text-muted">Trang trước</span>
                        <span class="mt-1 block font-semibold">{{ prev.title }}</span>
                    </a>
                    <span v-else />
                    <a v-if="next" :href="pageHref(next)" class="rounded-lg border border-line bg-paper p-4 text-right hover:bg-sky">
                        <span class="text-xs text-muted">Trang sau</span>
                        <span class="mt-1 block font-semibold">{{ next.title }}</span>
                    </a>
                </div>
            </template>

            <div v-else class="py-24 text-center">
                <p class="text-5xl font-semibold text-muted">404</p>
                <h1 class="mt-4 text-2xl">Không tìm thấy trang này</h1>
                <p class="mt-2 text-muted">Có thể trang đã đổi tên. Hãy chọn một mục ở danh sách bên trái.</p>
                <a :href="pageHref(pages[0])" class="mt-6 inline-block rounded-md bg-ginger px-5 py-2 text-sm font-semibold text-on-accent">
                    Về trang đầu tài liệu
                </a>
            </div>
        </main>

        <aside v-if="rendered?.headings.length" class="sticky top-16 hidden h-[calc(100vh-4rem)] w-52 shrink-0 self-start overflow-y-auto py-10 xl:block">
            <p class="mb-2 text-xs font-semibold text-muted">Trong trang này</p>
            <ul class="space-y-1.5 border-l border-line pl-3 text-[13px]">
                <li v-for="h in rendered.headings" :key="h.id" :class="h.level === 3 ? 'pl-3' : ''">
                    <a
                        :href="`#${h.id}`"
                        :class="active === h.id ? 'font-semibold text-ink' : 'text-muted hover:text-ink'"
                    >
                        {{ h.text }}
                    </a>
                </li>
            </ul>
        </aside>
    </div>
</template>
