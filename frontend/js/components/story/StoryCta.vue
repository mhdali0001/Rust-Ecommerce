<script setup>
import AppButton from '../AppButton.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { paths } = useSite();
</script>

<template>
    <section>
        <div v-reveal class="container inner">
            <h2>{{ content.text }}</h2>
            <AppButton variant="secondary" on-dark :href="paths.catalogs">{{ content.button }}</AppButton>
        </div>
    </section>
</template>

<style scoped>
section {
    background: var(--misk);
    color: var(--on-misk);
}
.inner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding-block: var(--space-12);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
    color: var(--on-misk);
}
@media (min-width: 761px) {
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
