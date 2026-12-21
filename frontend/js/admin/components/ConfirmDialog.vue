<script setup>
import BaseDialog from './BaseDialog.vue';
import { ui } from '../lib/actions';

const { text, label, danger, resolve } = ui.confirm;
function answer(yes) {
    ui.confirm = null;
    resolve(yes);
}
</script>

<template>
    <BaseDialog @close="answer(false)">
        <p>{{ text }}</p>
        <div class="dlg-foot">
            <button type="button" class="b" :class="danger ? 'danger' : 'primary'" @click="answer(true)">{{ label }}</button>
            <button type="button" class="b ghost" autofocus @click="answer(false)">إلغاء</button>
        </div>
    </BaseDialog>
</template>

<style scoped>
p {
    margin: 0;
    padding: var(--space-4) var(--space-3);
    font-size: 17px;
    white-space: pre-line;
}
</style>
