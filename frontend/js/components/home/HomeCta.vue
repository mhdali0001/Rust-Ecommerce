<script setup>
import WhatsappCta from './WhatsappCta.vue';
import WholesaleCta from '../WholesaleCta.vue';
import { useSite } from '../../composables/useSite';

defineProps({
    whatsapp: { type: Object, required: true },
    wholesale: { type: Object, required: true },
});

const { paths } = useSite();
</script>

<template>
    <section :aria-label="`${whatsapp.button} · ${wholesale.button}`">
        <div class="container grid">
            <WhatsappCta v-reveal :title="whatsapp.title" :button="whatsapp.button" />
            <WholesaleCta
                v-reveal
                :title="wholesale.title"
                :text="wholesale.text"
                :button="wholesale.button"
                :href="`${paths.contact}#randevu`"
            />
        </div>
    </section>
</template>

<style scoped>
.container {
    padding-block: 0 var(--section-space-mobile);
}
.grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
    gap: var(--space-3);
}
@media (min-width: 761px) {
    .container {
        padding-block-end: var(--section-space);
    }
}
</style>
