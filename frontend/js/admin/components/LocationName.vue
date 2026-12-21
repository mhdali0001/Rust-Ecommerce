<script setup>
import { locationName } from '../lib/format';

defineProps({ id: { type: Number, required: true } });
</script>

<template>
    <span class="place"><i class="dot" :class="'l' + id"></i>{{ locationName(id) }}</span>
</template>

<style scoped>
.place {
    display: inline-flex;
    align-items: center;
    gap: 6px;
}
</style>
