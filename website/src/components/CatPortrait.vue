<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { drawPortrait, drawStyle, petReady } from '../composables/usePet'
import { subscribe } from '../composables/useTicker'

const props = withDefaults(defineProps<{ name: string; style?: string; kind?: number; size?: number; animate?: boolean }>(), {
    kind: 0,
    size: 1,
    animate: true,
})

const canvas = ref<HTMLCanvasElement | null>(null)
const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
let visible = false
let unsubscribe: (() => void) | undefined
let observer: IntersectionObserver | undefined
// Mỗi thẻ lệch pha một chút để cả đàn mèo không cử động đồng loạt.
const offset = Math.random() * 10

function paint(t: number) {
    if (!canvas.value) return
    if (props.style) drawStyle(canvas.value, props.style, props.kind, t + offset, props.size, 0)
    else drawPortrait(canvas.value, props.name, props.kind, t + offset, props.size)
}

function sync() {
    unsubscribe?.()
    unsubscribe = undefined
    if (!petReady.value) return
    if (props.animate && visible && !reduceMotion) unsubscribe = subscribe(paint)
    else paint(1.5)
}

onMounted(() => {
    observer = new IntersectionObserver(([e]) => {
        visible = e.isIntersecting
        sync()
    })
    if (canvas.value) observer.observe(canvas.value)
})
watch(() => [petReady.value, props.name, props.style, props.kind, props.size, props.animate], sync)
onBeforeUnmount(() => {
    unsubscribe?.()
    observer?.disconnect()
})
</script>

<template>
    <canvas ref="canvas" aria-hidden="true" class="block" />
</template>
