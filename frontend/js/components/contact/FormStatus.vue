<script setup>
defineProps({
    /** { kind: 'wait' | 'ok' | 'fail', text } or null */
    status: { type: Object, default: null },
});
</script>

<template>
    <p role="status" aria-live="polite" :class="status?.kind" :hidden="!status">{{ status?.text }}</p>
</template>

<style scoped>
p {
    margin: var(--space-3) 0 0;
    padding: var(--space-3);
    border: var(--border-hairline) solid var(--line-strong);
}
.ok {
    border-color: var(--success);
    color: var(--success);
}
.fail {
    border-color: var(--danger);
    color: var(--danger);
}
</style>
