<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount } from 'vue'
import SiteHeader from './components/SiteHeader.vue'
import SiteFooter from './components/SiteFooter.vue'
import PetOverlay from './components/PetOverlay.vue'
import HomePage from './pages/HomePage.vue'
import DocsPage from './pages/DocsPage.vue'
import CharactersPage from './pages/CharactersPage.vue'
import StudioPage from './pages/StudioPage.vue'
import DownloadPage from './pages/DownloadPage.vue'
import { useRoute } from './composables/useRoute'

const { path, onLinkClick } = useRoute()
const isDocs = computed(() => path.value === 'docs' || path.value.startsWith('docs/'))

onMounted(() => document.addEventListener('click', onLinkClick))
onBeforeUnmount(() => document.removeEventListener('click', onLinkClick))
</script>

<template>
    <SiteHeader :path="path" />
    <DocsPage v-if="isDocs" :path="path" />
    <CharactersPage v-else-if="path === 'characters'" />
    <StudioPage v-else-if="path === 'studio'" />
    <DownloadPage v-else-if="path === 'download'" />
    <HomePage v-else />
    <SiteFooter />
    <PetOverlay v-if="!isDocs" />
</template>
