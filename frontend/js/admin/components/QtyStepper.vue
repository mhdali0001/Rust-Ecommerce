<script setup>
import AppIcon from './AppIcon.vue';

defineOptions({ inheritAttrs: false });
const props = defineProps({ min: { type: Number, default: 1 }, max: { type: Number, default: null } });
const value = defineModel({ type: [Number, String], required: true });

function step(by) {
    const next = (Number(value.value) || 0) + by;
    value.value = Math.max(props.min, props.max === null ? next : Math.min(props.max, next));
}
</script>

<template>
    <div class="stepper">
        <button type="button" aria-label="زيادة" @click="step(1)"><AppIcon name="plus" /></button>
        <input v-model="value" v-bind="$attrs" type="number" inputmode="numeric" step="1" :min="min" required />
        <button type="button" aria-label="إنقاص" @click="step(-1)"><AppIcon name="minus" /></button>
    </div>
</template>

<style scoped>
.stepper {
    display: flex;
    min-height: 44px;
    border: 1px solid var(--line-strong);
    background: var(--paper);
}
button {
    display: grid;
    place-items: center;
    flex: none;
    width: 44px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--ink);
    cursor: pointer;
}
button:hover {
    background: var(--amber-soft);
}
input {
    width: 100%;
    min-width: 48px;
    border: 0;
    background: transparent;
    color: var(--ink);
    font-size: 16px;
    font-weight: 500;
    text-align: center;
    appearance: textfield;
}
input::-webkit-inner-spin-button {
    appearance: none;
}
.stepper:focus-within {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
}
input:focus {
    outline: none;
}
</style>
