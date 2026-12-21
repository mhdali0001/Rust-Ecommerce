<script setup>
import { money } from '../lib/format';

/** state: full, partial (some costs are missing: approximate) or none (unknown). */
defineProps({ value: { type: Number, default: null }, state: { type: String, default: 'full' } });
</script>

<template>
    <span v-if="value === null || state === 'none'" class="muted" title="أدخل تكلفة المنتجات لمعرفة الربح">—</span>
    <span v-else :class="value < 0 ? 'bad-text' : 'good'">
        {{ state === 'partial' ? '≈ ' : '' }}{{ value < 0 ? 'خسارة ' : '' }}{{ money(Math.abs(value)) }}
    </span>
</template>
