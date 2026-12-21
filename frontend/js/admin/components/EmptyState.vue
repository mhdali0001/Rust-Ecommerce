<script setup>
import AppIcon from './AppIcon.vue';

defineProps({ icon: { type: String, required: true }, text: { type: String, required: true } });
</script>

<template>
    <div class="empty">
        <AppIcon :name="icon" />
        <p>{{ text }}</p>
        <slot />
    </div>
</template>

<style scoped>
.empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    padding: var(--space-4) var(--space-3);
    color: var(--ink-muted);
}
.empty .i {
    width: 28px;
    height: 28px;
    stroke-width: 1.4;
}
p {
    margin: 0;
}
</style>
