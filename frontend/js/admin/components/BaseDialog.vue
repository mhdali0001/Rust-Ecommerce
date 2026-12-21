<script setup>
import { onMounted, useTemplateRef } from 'vue';
import AppIcon from './AppIcon.vue';

/** Open for as long as it is rendered: use it with v-if. Closes with Escape, the X and the backdrop. */
defineProps({ title: { type: String, default: '' } });
defineEmits(['close']);

const dialog = useTemplateRef('dialog');
onMounted(() => dialog.value.showModal());
</script>

<template>
    <Teleport to="body">
        <dialog
            ref="dialog"
            class="dlg"
            :aria-label="title || null"
            @cancel.prevent="$emit('close')"
            @mousedown.self="$emit('close')"
        >
            <div v-if="title" class="dlg-head">
                <h2>{{ title }}</h2>
                <button type="button" class="b icon ghost" aria-label="إغلاق" @click="$emit('close')"><AppIcon name="x" /></button>
            </div>
            <slot />
        </dialog>
    </Teleport>
</template>
