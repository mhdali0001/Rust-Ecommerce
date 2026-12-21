<script setup>
import { ICONS } from '../lib/icons';

defineProps({ name: { type: String, required: true } });
</script>

<template>
    <!-- eslint-disable-next-line vue/no-v-html : fixed drawings from lib/icons.js -->
    <svg class="i" viewBox="0 0 24 24" aria-hidden="true" v-html="ICONS[name]" />
</template>
