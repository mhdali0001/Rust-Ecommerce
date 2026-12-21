<script setup>
import PromiseList from '../PromiseList.vue';

defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section aria-labelledby="promises-title">
        <div class="container">
            <div v-reveal class="head">
                <p class="eyebrow">{{ content.eyebrow }}</p>
                <h2 id="promises-title">{{ content.title }}</h2>
            </div>
            <PromiseList :items="content.items" />
        </div>
    </section>
</template>

<style scoped>
section {
    border-block: var(--border-hairline) solid var(--line);
}
.container {
    display: grid;
    gap: var(--space-4);
    padding-block: var(--space-6);
}
.head {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
}
h2 {
    font-size: var(--fs-kb-h3-mobile);
    line-height: 1.35;
    font-weight: 500;
}
@media (min-width: 761px) {
    h2 {
        font-size: var(--fs-kb-h3);
        line-height: var(--lh-kb-h3);
    }
}
.eyebrow {
    line-height: 16px;
}
</style>
