<script setup>
import { computed } from 'vue';
import { n } from '../lib/format';

const props = defineProps({ move: { type: Object, required: true } });
/** A stock count stores the difference it found, which can be negative. */
const sign = computed(() => {
    const { type, qty } = props.move;
    if (type === 'transfer') return '';
    return type === 'in' || (type === 'adjust' && qty > 0) ? '+' : '−';
});
</script>

<template>
    <b class="num nowrap" dir="ltr" :class="{ good: sign === '+', 'bad-text': sign === '−' }">
        {{ sign }}{{ n(Math.abs(move.qty)) }}
    </b>
</template>
