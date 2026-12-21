<script setup>
import { computed } from 'vue';
import { percent } from '../lib/format';

/** The change against an earlier value. The arrow and text carry the meaning, the colour only supports it. */
const props = defineProps({
    now: { type: Number, default: null },
    before: { type: Number, default: null },
    vs: { type: String, default: '' },
    /** For expenses a rise is bad. */
    upIsGood: { type: Boolean, default: true },
});
const change = computed(() =>
    props.now === null || props.before === null || Math.abs(props.before) < 0.005
        ? null
        : ((props.now - props.before) / Math.abs(props.before)) * 100,
);
</script>

<template>
    <span v-if="change !== null" class="nowrap">
        <b :class="change >= 0 === upIsGood ? 'good' : 'bad-text'">{{ change >= 0 ? '▲' : '▼' }} {{ percent(Math.abs(change)) }}</b>
        {{ vs }}
    </span>
    <slot v-else />
</template>

<style scoped>
b {
    font-weight: 500;
}
</style>
