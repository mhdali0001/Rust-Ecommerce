<script setup>
import AppButton from '../AppButton.vue';
import FormStatus from './FormStatus.vue';
import SiteLink from '../SiteLink.vue';
import { useSite } from '../../composables/useSite';

/** What both contact forms share: heading, required note, bot trap, KVKK consent, submit button and status line. */
defineProps({
    /** From composables/useSiteForm.js */
    form: { type: Object, required: true },
    /** Prefix of the field ids: "m" or "a". */
    idPrefix: { type: String, required: true },
    title: { type: String, required: true },
    titleId: { type: String, default: null },
    lead: { type: String, default: null },
    submitLabel: { type: String, required: true },
    content: { type: Object, required: true },
});

const { paths } = useSite();
</script>

<template>
    <form v-reveal novalidate @submit.prevent="form.submit()">
        <h2 :id="titleId">{{ title }}</h2>
        <p v-if="lead" class="lead-sm">{{ lead }}</p>
        <p class="req-note"><span aria-hidden="true">*</span> {{ content.validation.required }}</p>
        <slot />
        <div class="az-hp" aria-hidden="true">
            <label>
                Web site <input v-model="form.values.website" type="text" tabindex="-1" autocomplete="off" />
            </label>
        </div>
        <div class="consent">
            <label class="az-check" :for="`${idPrefix}-consent`">
                <input
                    :id="`${idPrefix}-consent`"
                    v-model="form.values.consent"
                    type="checkbox"
                    aria-required="true"
                    :aria-invalid="form.errorOf('consent') ? 'true' : null"
                    :aria-describedby="form.errorOf('consent') ? `${idPrefix}-consent-err` : null"
                    @blur="form.touch('consent')"
                />
                <!-- prettier-ignore -->
                <span>{{ content.consent.before }}<SiteLink target="_blank" rel="noopener" :href="paths.kvkk">{{ content.consent.linkText }}</SiteLink>{{ content.consent.after }} <span aria-hidden="true">*</span></span>
            </label>
            <p :id="`${idPrefix}-consent-err`" class="err" role="alert" :hidden="!form.errorOf('consent')">
                {{ form.errorOf('consent') }}
            </p>
        </div>
        <div class="actions">
            <AppButton type="submit" class="submit" :disabled="form.sending.value">
                {{ form.sending.value ? content.message.sending : submitLabel }}
            </AppButton>
            <slot name="actions" />
        </div>
        <FormStatus :status="form.status.value" />
    </form>
</template>

<style scoped>
form {
    box-sizing: border-box;
    padding: var(--space-4);
    background: var(--paper);
    border: var(--border-hairline) solid var(--line-strong);
}
h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--fs-kb-h2);
    line-height: 1.2;
    scroll-margin-top: calc(var(--nav-height) + var(--space-3));
}
.lead-sm {
    max-width: 62ch;
    margin: 0 0 var(--space-4);
    color: var(--ink-muted);
}
.req-note {
    margin: 0 0 var(--space-3);
    color: var(--ink-muted);
}
.consent {
    margin: 0 0 var(--space-3);
}
.err {
    margin: 6px 0 0;
    color: var(--danger);
}
.actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
}
.submit {
    padding-inline: var(--space-6);
    font-weight: 600;
    white-space: normal;
    line-height: var(--lh-kb-body);
}
@media (min-width: 761px) {
    form {
        padding: var(--space-6);
    }
}
</style>
