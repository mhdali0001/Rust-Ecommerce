<script setup>
import HowWeStarted from '../components/story/HowWeStarted.vue';
import StoryCover from '../components/story/StoryCover.vue';
import StoryCta from '../components/story/StoryCta.vue';
import StoryJourney from '../components/story/StoryJourney.vue';
import StoryPhotos from '../components/story/StoryPhotos.vue';
import StoryTrademark from '../components/story/StoryTrademark.vue';
import StoryValues from '../components/story/StoryValues.vue';

defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <StoryCover :content="content.cover" />
    <HowWeStarted :content="content.how" />
    <StoryValues :content="content.values" />
    <StoryJourney :content="content.journey" />
    <StoryPhotos :photos="content.photos" />
    <StoryTrademark :content="content.trademark" />
    <StoryCta :content="content.cta" />
</template>
