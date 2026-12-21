<script setup>
import AppButton from '../AppButton.vue';
import { useSite } from '../../composables/useSite';

defineProps({
    title: { type: String, required: true },
    button: { type: String, required: true },
});

const { newTab, whatsappUrl } = useSite();
</script>

<template>
    <div class="whatsapp-cta">
        <h2>{{ title }}</h2>
        <AppButton
            target="_blank"
            rel="noopener"
            data-umami-event="whatsapp_click"
            data-umami-event-location="home_cta"
            :href="whatsappUrl"
        >
            {{ button }} <span class="visually-hidden">{{ newTab }}</span>
        </AppButton>
    </div>
</template>

<style scoped>
.whatsapp-cta {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-4);
    background: var(--ham-raised);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h3-mobile);
    line-height: 1.35;
    font-weight: 500;
}
a {
    margin-top: var(--space-1);
}
@media (min-width: 761px) {
    .whatsapp-cta {
        padding: var(--space-6);
    }
    h2 {
        font-size: var(--fs-kb-h3);
        line-height: var(--lh-kb-h3);
    }
}
</style>
