<script setup>
import { computed } from 'vue';

const props = defineProps({
    value: { type: Number, required: true },
    label: { type: String, required: true },
    size: { type: Number, default: 16 },
});

const width = computed(() => `${(Math.min(5, Math.max(0, props.value)) / 5) * 100}%`);
const STAR = 'M12 2.6l2.9 6 6.5.9-4.7 4.6 1.1 6.5L12 17.5l-5.8 3.1 1.1-6.5L2.6 9.5l6.5-.9z';
</script>

<template>
    <span class="stars" role="img" :aria-label="label" :style="{ '--size': `${size}px` }">
        <span v-for="layer in ['empty', 'full']" :key="layer" :class="layer" :style="layer === 'full' ? { width } : null">
            <svg v-for="n in 5" :key="n" viewBox="0 0 24 24" aria-hidden="true"><path :d="STAR" /></svg>
        </span>
    </span>
</template>

<style scoped>
.stars {
    position: relative;
    display: inline-block;
    line-height: 0;
}
.empty,
.full {
    display: flex;
    overflow: hidden;
}
.full {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
}
svg {
    flex: none;
    width: var(--size);
    height: var(--size);
    stroke: var(--amber-text);
    stroke-width: 1.4;
    stroke-linejoin: round;
    fill: none;
}
.full svg {
    fill: var(--amber);
}
</style>
