<script setup>
import { computed } from 'vue';

/** Ranked amounts with a thin bar. The slots give the name, the amount and a line below it. */
const props = defineProps({ items: { type: Array, required: true }, value: { type: Function, required: true } });
const most = computed(() => Math.max(1, ...props.items.map(props.value)));
</script>

<template>
    <ol>
        <li v-for="item in items" :key="item.pid ?? item.name">
            <div class="row between">
                <span class="grow"><slot name="name" :item="item">{{ item.name }}</slot></span>
                <b class="num"><slot name="amount" :item="item" /></b>
            </div>
            <span class="bar" aria-hidden="true"><i :style="{ width: Math.max(0, (value(item) / most) * 100) + '%' }"></i></span>
            <small class="muted"><slot name="more" :item="item" /></small>
        </li>
    </ol>
</template>

<style scoped>
ol {
    display: grid;
    gap: 16px;
    margin: 0;
    padding: var(--space-3);
    list-style: none;
}
b {
    font-weight: 600;
}
.bar {
    display: block;
    height: 6px;
    margin-block: 4px;
    background: var(--ham);
}
.bar i {
    display: block;
    height: 100%;
    border-start-end-radius: 3px;
    border-end-end-radius: 3px;
    background: var(--oud);
}
@media print {
    .bar,
    .bar i {
        print-color-adjust: exact;
    }
}
</style>
