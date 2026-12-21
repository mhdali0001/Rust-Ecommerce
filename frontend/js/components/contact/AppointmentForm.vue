<script setup>
import { computed } from 'vue';
import AppButton from '../AppButton.vue';
import FormField from './FormField.vue';
import SiteForm from './SiteForm.vue';
import { useSite, whatsappLink } from '../../composables/useSite';
import { isAccepted, isFilled, isPhone, useSiteForm } from '../../composables/useSiteForm';

const props = defineProps({
    content: { type: Object, required: true },
    catalogs: { type: Array, required: true },
    enabled: { type: Boolean, required: true },
});

const { common, site, locale, newTab } = useSite();
const { appointment, message, validation } = props.content;
const whatsappUrl = computed(() => whatsappLink(site.value, appointment.whatsappMessage));
const catalogNames = props.catalogs.map((catalog) => ({
    id: catalog.id,
    name: common.value.catalogs[catalog.nameKey],
}));

const form = useSiteForm({
    type: 'appointment',
    enabled: props.enabled,
    locale: locale.value,
    initial: {
        name: '',
        company: '',
        city: '',
        phone: '',
        when: '',
        catalogs: [],
        note: '',
        consent: false,
        website: '',
    },
    rules: {
        name: { valid: isFilled, error: validation.name, id: 'a-name' },
        company: { valid: isFilled, error: validation.required, id: 'a-company' },
        city: { valid: isFilled, error: validation.required, id: 'a-city' },
        phone: { valid: isPhone, error: validation.phone, id: 'a-phone' },
        when: { valid: isFilled, error: validation.appointment, id: 'a-when' },
        consent: { valid: isAccepted, error: validation.consent, id: 'a-consent' },
    },
    messages: { ...validation, sending: message.sending, success: appointment.success },
    payload: ({ name, company, city, phone, when, catalogs, note }) => ({
        name: name.trim(),
        company: company.trim(),
        city: city.trim(),
        phone: phone.trim(),
        when,
        catalogs: catalogNames.filter((catalog) => catalogs.includes(catalog.id)).map((catalog) => catalog.name),
        note: note.trim(),
    }),
});
const { values, errorOf, touch } = form;

const textFields = [
    { key: 'name', autocomplete: 'name', maxlength: 120 },
    { key: 'company', autocomplete: 'organization', maxlength: 160 },
    { key: 'city', autocomplete: 'address-level2', maxlength: 80 },
    { key: 'phone', type: 'tel', inputmode: 'tel', autocomplete: 'tel', maxlength: 30 },
    { key: 'when', type: 'datetime-local' },
];
</script>

<template>
    <SiteForm
        id-prefix="a"
        title-id="randevu"
        :form="form"
        :title="appointment.title"
        :lead="appointment.text"
        :submit-label="appointment.submit"
        :content="content"
    >
        <FormField
            v-for="{ key, type = 'text', ...attributes } in textFields"
            :id="`a-${key}`"
            :key="key"
            v-slot="{ control }"
            required
            :label="appointment.fields[key]"
            :error="errorOf(key)"
        >
            <input v-bind="{ ...control, ...attributes }" v-model="values[key]" :type="type" @blur="touch(key)" />
        </FormField>
        <fieldset>
            <legend>{{ appointment.fields.catalogs }}</legend>
            <label v-for="catalog in catalogNames" :key="catalog.id" class="az-check" :for="`a-cat-${catalog.id}`">
                <input :id="`a-cat-${catalog.id}`" v-model="values.catalogs" type="checkbox" :value="catalog.id" />
                <span>{{ catalog.name }}</span>
            </label>
        </fieldset>
        <FormField id="a-note" v-slot="{ control }" :label="appointment.fields.note">
            <textarea v-bind="control" v-model="values.note" rows="3" maxlength="1000"></textarea>
        </FormField>

        <template #actions>
            <AppButton
                variant="secondary"
                target="_blank"
                rel="noopener"
                data-umami-event="whatsapp_click"
                data-umami-event-location="appointment"
                :href="whatsappUrl"
            >
                {{ appointment.whatsapp }} <span class="visually-hidden">{{ newTab }}</span>
            </AppButton>
        </template>
    </SiteForm>
</template>

<style scoped>
fieldset {
    min-inline-size: 0;
    margin: 0 0 var(--space-3);
    padding: 0;
    border: 0;
}
legend {
    display: block;
    margin-bottom: 6px;
    padding: 0;
}
</style>
