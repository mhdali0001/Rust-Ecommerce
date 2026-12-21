<script setup>
import FormField from './FormField.vue';
import SiteForm from './SiteForm.vue';
import { useSite } from '../../composables/useSite';
import { isAccepted, isEmailOrPhone, isFilled, useSiteForm } from '../../composables/useSiteForm';

const props = defineProps({
    content: { type: Object, required: true },
    enabled: { type: Boolean, required: true },
});

const { locale } = useSite();
const { message, validation } = props.content;

const form = useSiteForm({
    type: 'message',
    enabled: props.enabled,
    locale: locale.value,
    initial: { name: '', contact: '', subject: message.subjects[0], body: '', consent: false, website: '' },
    rules: {
        name: { valid: isFilled, error: validation.name, id: 'm-name' },
        contact: { valid: isEmailOrPhone, error: validation.contact, id: 'm-contact' },
        body: { valid: isFilled, error: validation.message, id: 'm-body' },
        consent: { valid: isAccepted, error: validation.consent, id: 'm-consent' },
    },
    messages: { ...validation, sending: message.sending, success: message.success },
    payload: ({ name, contact, subject, body }) => ({
        name: name.trim(),
        contact: contact.trim(),
        subject,
        body: body.trim(),
    }),
});
const { values, errorOf, touch } = form;
</script>

<template>
    <SiteForm id-prefix="m" :form="form" :title="message.title" :submit-label="message.submit" :content="content">
        <FormField id="m-name" v-slot="{ control }" :label="message.fields.name" required :error="errorOf('name')">
            <input
                v-bind="control"
                v-model="values.name"
                type="text"
                autocomplete="name"
                maxlength="120"
                @blur="touch('name')"
            />
        </FormField>
        <FormField
            id="m-contact"
            v-slot="{ control }"
            :label="message.fields.contact"
            required
            :error="errorOf('contact')"
        >
            <input
                v-bind="control"
                v-model="values.contact"
                type="text"
                autocomplete="email"
                maxlength="160"
                @blur="touch('contact')"
            />
        </FormField>
        <FormField id="m-subject" v-slot="{ control }" :label="message.fields.subject">
            <select v-bind="control" v-model="values.subject">
                <option v-for="subject in message.subjects" :key="subject" :value="subject">{{ subject }}</option>
            </select>
        </FormField>
        <FormField id="m-body" v-slot="{ control }" :label="message.fields.body" required :error="errorOf('body')">
            <textarea
                v-bind="control"
                v-model="values.body"
                rows="6"
                maxlength="3000"
                @blur="touch('body')"
            ></textarea>
        </FormField>
    </SiteForm>
</template>
