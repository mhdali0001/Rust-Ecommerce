<script setup>
/** A product picture on white, or the first letter of its name when it has none. */
defineProps({
    src: { type: String, default: null },
    name: { type: String, required: true },
    eager: { type: Boolean, default: false },
});
</script>

<template>
    <span class="photo">
        <img v-if="src" :src="src" :alt="name" :loading="eager ? 'eager' : 'lazy'" />
        <span v-else class="letter" aria-hidden="true">{{ [...name][0] }}</span>
    </span>
</template>

<style scoped>
.photo {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    background: var(--paper);
}
img {
    width: 100%;
    height: 100%;
    object-fit: contain;
}
.letter {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    background: var(--oud-soft);
    color: var(--oud);
    font-size: clamp(32px, 8vw, 64px);
    font-weight: 300;
}
</style>
