<script setup>
/** The title of a page, one line about it, and its main buttons. */
defineProps({ title: { type: String, required: true }, lead: { type: String, default: '' } });
</script>

<template>
    <header class="head">
        <div class="grow">
            <h1>{{ title }}</h1>
            <p v-if="lead">{{ lead }}</p>
        </div>
        <div v-if="$slots.default" class="row no-print"><slot /></div>
    </header>
</template>

<style scoped>
.head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px var(--space-3);
}
.grow {
    flex: 1 1 240px;
}
h1 {
    font-family: inherit;
    font-size: clamp(22px, 3vw, 30px);
    font-weight: 600;
    line-height: 1.4;
    overflow-wrap: anywhere;
}
p {
    margin: 2px 0 0;
    color: var(--ink-muted);
}
</style>
