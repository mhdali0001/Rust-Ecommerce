<script setup>
import AppointmentForm from '../components/contact/AppointmentForm.vue';
import ContactCards from '../components/contact/ContactCards.vue';
import ContactPromises from '../components/contact/ContactPromises.vue';
import MessageForm from '../components/contact/MessageForm.vue';
import OfficialInfo from '../components/contact/OfficialInfo.vue';

defineProps({
    content: { type: Object, required: true },
    catalogs: { type: Array, required: true },
    formsEnabled: { type: Boolean, required: true },
});
</script>

<template>
    <ContactCards :content="content" />
    <div class="forms container">
        <MessageForm :content="content" :enabled="formsEnabled" />
        <AppointmentForm :content="content" :catalogs="catalogs" :enabled="formsEnabled" />
    </div>
    <OfficialInfo :content="content" />
    <ContactPromises :content="content.promises" />
</template>

<style scoped>
.forms {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-8);
    padding-block: var(--section-space-mobile);
}
@media (min-width: 761px) {
    .forms {
        grid-template-columns: repeat(2, minmax(0, 1fr));
        align-items: start;
        padding-block: var(--section-space);
    }
}
</style>
