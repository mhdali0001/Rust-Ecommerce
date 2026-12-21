<script setup>
import UsageCategory from '../components/usage/UsageCategory.vue';
import UsageCta from '../components/usage/UsageCta.vue';
import UsageIntro from '../components/usage/UsageIntro.vue';

defineProps({
    content: { type: Object, required: true },
    site: { type: Object, required: true },
});

// In the order of content.groups.
const TONES = ['oud', 'misk', 'amber', 'gul'];
const HEADING_IDS = ['esans-title', 'cubuk-title', 'arac-title', 'misvak-title'];
</script>

<template>
    <UsageIntro :content="content.header" />
    <UsageCategory
        v-for="(group, index) in content.groups"
        :key="group.name"
        :group="group"
        :labels="content.labels"
        :tone="TONES[index]"
        :heading-id="HEADING_IDS[index]"
        :photo="site.usagePhotos[index]"
        :flip="index % 2 === 1"
    />
    <UsageCta :content="content.cta" />
</template>
