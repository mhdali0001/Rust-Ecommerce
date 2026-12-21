<script setup>
import { onMounted, ref } from 'vue';
import AppIcon from './AppIcon.vue';
import { ui } from '../lib/actions';

/** Opens the camera and emits the code it reads. Hidden on devices without a camera. */
const emit = defineEmits(['code']);
const available = ref(false);
onMounted(() => (available.value = Boolean(navigator.mediaDevices?.getUserMedia)));
</script>

<template>
    <button
        v-if="available"
        type="button"
        class="b icon"
        title="امسح الباركود بالكاميرا"
        aria-label="امسح الباركود بالكاميرا"
        @click="ui.scan = (code) => emit('code', code)"
    >
        <AppIcon name="scan" />
    </button>
</template>
