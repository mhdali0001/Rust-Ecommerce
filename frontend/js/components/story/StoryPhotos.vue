<script setup>
import AppImage from '../AppImage.vue';
import { useSite } from '../../composables/useSite';

defineProps({ photos: { type: Array, required: true } });

const { site } = useSite();
</script>

<template>
    <section class="container">
        <figure v-for="(photo, index) in photos" :key="index" v-reveal:mask>
            <AppImage fill sizes="(max-width: 760px) 100vw, 380px" :name="site.storyPhotos[index]" :alt="photo.alt" />
        </figure>
    </section>
</template>

<style scoped>
section {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-3);
    padding-block-end: var(--section-space-mobile);
}
figure {
    position: relative;
    aspect-ratio: 8/7;
    margin: 0;
    overflow: clip;
    background: var(--oud-soft);
}
figure img {
    object-fit: cover;
}
@media (min-width: 761px) {
    section {
        padding-block-end: var(--space-16);
    }
}
</style>
