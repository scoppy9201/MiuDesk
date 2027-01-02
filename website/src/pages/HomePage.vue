<script setup lang="ts">
import HeroSection from '../components/HeroSection.vue'
import CrewSection from '../components/CrewSection.vue'
import StepsSection from '../components/StepsSection.vue'
import DownloadSection from '../components/DownloadSection.vue'
</script>

<template>
    <main id="main">
        <HeroSection />
        <CrewSection />
        <StepsSection />
        <div class="pt-28"><DownloadSection /></div>
    </main>
</template>
