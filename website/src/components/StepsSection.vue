<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { RELEASES } from '../data/content'

const base = import.meta.env.BASE_URL
const steps = [
    { title: 'Tải MiuDesk về máy', body: 'Giải nén rồi mở miudesk.exe. Không cần cài đặt, không cần tài khoản.', href: RELEASES, cta: 'Tải cho Windows' },
    { title: 'Chọn một bạn nhỏ', body: 'Miu mướp cam có sẵn ngay. Muốn đổi thì chọn trong 91 nhân vật hoặc tự tạo kiểu riêng.', href: `${base}characters`, cta: 'Xem nhân vật' },
    { title: 'Để bạn nhỏ chạy theo chuột', body: 'Bạn nhỏ đi theo con trỏ, rình vồ khi bạn trêu và ngủ khi bạn đi vắng. Chuột vẫn bấm xuyên qua.', href: `${base}studio`, cta: 'Thử ngay trên web' },
]
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 pt-28 sm:px-6">
        <div class="grid items-center gap-12 lg:grid-cols-[1.4fr_1fr]">
            <div>
                <h2 class="text-[2.4rem] leading-[1.05] md:text-[3.4rem]">Bắt đầu trong một phút</h2>
                <ol class="mt-10 grid gap-5">
                    <li v-for="(s, i) in steps" :key="s.title" class="flex gap-5 rounded-[2rem] border-2 border-line bg-paper p-6">
                        <span class="flex size-12 flex-none items-center justify-center rounded-full border-2 border-ink bg-[#fde5d3] text-[20px] font-black">{{ i + 1 }}</span>
                        <div class="flex-1">
                            <h3 class="text-[22px]">{{ s.title }}</h3>
                            <p class="mt-1 text-[17px] leading-relaxed text-muted">{{ s.body }}</p>
                            <a :href="s.href" class="mt-3 inline-block text-[16px] font-extrabold text-ginger-deep underline-offset-4 hover:underline">{{ s.cta }}</a>
                        </div>
                    </li>
                </ol>
            </div>
            <div class="hidden justify-center rounded-[2.5rem] bg-[#ebe3f7] py-16 lg:flex" aria-hidden="true">
                <CatPortrait name="Gấu Mật" :kind="0" :size="1.7" />
            </div>
        </div>
    </section>
</template>
