<script setup>
import { computed } from 'vue';

/** Responsive photo from public/images, stored as {name}-{width}.webp. */
const props = defineProps({
    name: { type: String, required: true },
    alt: { type: String, default: '' },
    widths: { type: Array, default: () => [400, 800] },
    sizes: { type: String, required: true },
    /** Above the fold: load right away. */
    priority: { type: Boolean, default: false },
    /** Cover the nearest positioned parent. */
    fill: { type: Boolean, default: false },
});

const url = (width) => `/images/${props.name}-${width}.webp`;
const src = computed(() => url(props.widths.at(-1)));
const srcset = computed(() => props.widths.map((width) => `${url(width)} ${width}w`).join(', '));
</script>

<template>
    <img
        :alt="alt"
        :loading="priority ? 'eager' : 'lazy'"
        :fetchpriority="priority ? 'high' : 'auto'"
        :sizes="priority ? sizes : `auto, ${sizes}`"
        :srcset="srcset"
        :src="src"
        :class="{ fill }"
    />
</template>

<style scoped>
.fill {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
}
</style>
