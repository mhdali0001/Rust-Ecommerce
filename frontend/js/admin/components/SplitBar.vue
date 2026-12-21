<script setup>
import { computed } from 'vue';
import LocationName from './LocationName.vue';
import { percent } from '../lib/format';

/** How something is shared between the two locations. */
const props = defineProps({ first: { type: Number, required: true }, second: { type: Number, required: true }, show: { type: Function, required: true } });
const share = computed(() => {
    const total = props.first + props.second;
    return total > 0 ? Math.round((props.first / total) * 100) : 50;
});
</script>

<template>
    <div>
        <div class="bar" aria-hidden="true">
            <i class="one" :style="{ flexGrow: share }"></i>
            <i class="two" :style="{ flexGrow: 100 - share }"></i>
        </div>
        <div class="row between">
            <span class="row"><LocationName :id="1" /> <b class="num">{{ show(first) }}</b> <small class="muted">{{ percent(share) }}</small></span>
            <span class="row"><LocationName :id="2" /> <b class="num">{{ show(second) }}</b> <small class="muted">{{ percent(100 - share) }}</small></span>
        </div>
    </div>
</template>

<style scoped>
.bar {
    display: flex;
    gap: 2px;
    height: 16px;
    margin-bottom: 12px;
}
.bar i {
    flex-basis: 0;
}
.one {
    background: var(--loc1);
}
.two {
    background: var(--loc2);
}
@media print {
    .bar i {
        print-color-adjust: exact;
    }
}
</style>
