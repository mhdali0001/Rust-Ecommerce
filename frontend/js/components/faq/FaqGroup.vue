<script setup>
import AccordionItem from './AccordionItem.vue';

defineProps({
    id: { type: String, required: true },
    group: { type: Object, required: true },
});
</script>

<template>
    <div :id="id" class="faq-group">
        <section v-reveal :aria-labelledby="`${id}-title`">
            <h2 :id="`${id}-title`">{{ group.title }}</h2>
            <div class="list">
                <AccordionItem
                    v-for="(item, index) in group.items"
                    :id="`${id}-${index + 1}`"
                    :key="item.q"
                    :question="item.q"
                    :answer="item.a"
                />
            </div>
        </section>
    </div>
</template>

<style scoped>
.faq-group {
    display: block;
    margin-top: var(--space-8);
    scroll-margin-top: var(--space-12);
}
h2 {
    margin: 0 0 var(--space-2);
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.3;
    color: var(--ink);
}
.list {
    border-top: var(--border-hairline) solid var(--line);
}
@media (min-width: 761px) {
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
