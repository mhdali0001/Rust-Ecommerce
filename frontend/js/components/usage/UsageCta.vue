<script setup>
import AppButton from '../AppButton.vue';
import SiteLink from '../SiteLink.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { site, paths, newTab } = useSite();
</script>

<template>
    <section :aria-label="content.text">
        <div v-reveal class="container inner">
            <p class="text">{{ content.text }}</p>
            <div class="actions">
                <AppButton
                    target="_blank"
                    rel="noopener"
                    data-umami-event="whatsapp_click"
                    data-umami-event-location="usage"
                    :href="site.contact.whatsapp.url"
                >
                    {{ content.button }} <span class="visually-hidden">{{ newTab }}</span>
                </AppButton>
                <SiteLink class="faq-link" :href="paths.faq">{{ content.faqLink }} →</SiteLink>
            </div>
        </div>
    </section>
</template>

<style scoped>
section {
    padding-block: var(--section-space-mobile);
    background: var(--ham);
    border-top: var(--border-hairline) solid var(--line);
}
.inner {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-4);
}
.text {
    margin: 0;
    font-size: var(--fs-kb-lead-mobile);
    font-weight: 500;
    color: var(--ink);
}
.actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4);
}
.faq-link {
    font-size: var(--fs-kb-body);
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 3px;
}
.faq-link:hover {
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    section {
        padding-block: var(--section-space);
    }
    .inner {
        flex-direction: row;
        align-items: center;
        justify-content: space-between;
    }
    .text {
        font-size: var(--fs-kb-lead);
    }
}
</style>
