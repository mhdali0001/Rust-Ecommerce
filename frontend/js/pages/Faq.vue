<script setup>
import { computed, onBeforeUnmount, onMounted } from 'vue';
import FaqCta from '../components/faq/FaqCta.vue';
import FaqGroup from '../components/faq/FaqGroup.vue';
import FaqNav from '../components/faq/FaqNav.vue';

const props = defineProps({
    content: { type: Object, required: true },
    site: { type: Object, required: true },
});

const groups = computed(() =>
    props.content.groups.map((group, index) => ({ ...group, id: props.site.faqGroups[index] })),
);

/** A link to a single question, e.g. /sss/#urunler-2, opens it. */
function openLinkedQuestion() {
    const target = document.getElementById(decodeURIComponent(window.location.hash.slice(1)));
    if (target instanceof HTMLDetailsElement) target.open = true;
}

onMounted(() => {
    openLinkedQuestion();
    window.addEventListener('hashchange', openLinkedQuestion);
});
onBeforeUnmount(() => window.removeEventListener('hashchange', openLinkedQuestion));
</script>

<template>
    <div class="faq">
        <FaqNav :header="content.header" :groups="groups" />
        <FaqGroup v-for="group in groups" :id="group.id" :key="group.id" :group="group" />
        <FaqCta :content="content.cta" />
    </div>
</template>

<style scoped>
.faq {
    box-sizing: border-box;
    max-width: 760px;
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter);
    text-align: start;
}
@media (min-width: 761px) {
    .faq {
        padding-block: var(--section-space);
    }
}
</style>
