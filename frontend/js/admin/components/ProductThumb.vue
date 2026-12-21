<script setup>
import { ui } from '../lib/actions';

/** A small product picture. With `full` it opens large. */
const props = defineProps({
    src: { type: String, default: null },
    full: { type: String, default: null },
    name: { type: String, required: true },
    size: { type: Number, default: 44 },
});
const enlarge = () => (ui.picture = { src: props.full, name: props.name });
</script>

<template>
    <button v-if="src && full" type="button" class="thumb" :style="{ '--s': size + 'px' }" :aria-label="'تكبير صورة ' + name" @click.stop="enlarge">
        <img :src="src" alt="" loading="lazy" />
    </button>
    <span v-else class="thumb" :style="{ '--s': size + 'px' }" aria-hidden="true">
        <img v-if="src" :src="src" alt="" loading="lazy" />
        <template v-else>{{ [...name][0] }}</template>
    </span>
</template>

<style scoped>
.thumb {
    display: inline-grid;
    place-items: center;
    flex: none;
    width: var(--s);
    height: var(--s);
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 0;
    background: var(--oud-soft);
    color: var(--oud);
    font-weight: 500;
}
button.thumb {
    cursor: zoom-in;
}
img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    background: var(--paper);
}
</style>
