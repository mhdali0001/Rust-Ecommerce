<script setup>
import AppButton from '../AppButton.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { paths, newTab, whatsappUrl } = useSite();
</script>

<template>
    <section aria-labelledby="faq-cta-text">
        <p id="faq-cta-text" v-reveal class="text">{{ content.text }}</p>
        <div v-reveal class="actions">
            <AppButton
                on-dark
                target="_blank"
                rel="noopener"
                data-umami-event="whatsapp_click"
                data-umami-event-location="faq"
                :href="whatsappUrl"
            >
                {{ content.whatsapp }} <span class="visually-hidden">{{ newTab }}</span>
            </AppButton>
            <AppButton variant="secondary" on-dark :href="paths.contact">{{ content.contact }}</AppButton>
        </div>
    </section>
</template>

<style scoped>
section {
    margin-top: var(--space-8);
    padding: var(--space-5) var(--space-3);
    background: var(--oud);
    color: var(--ham);
}
.text {
    margin: 0 0 var(--space-3);
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.5;
    font-weight: 500;
}
.actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
}
a:focus-visible {
    outline-color: var(--ham);
}
@media (min-width: 761px) {
    section {
        padding: var(--space-6);
    }
    .text {
        font-size: var(--fs-kb-lead);
    }
}
</style>
