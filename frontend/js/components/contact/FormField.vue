<script setup>
defineProps({
    /** Id of the control in the slot; its error text gets the id "{id}-err". */
    id: { type: String, required: true },
    label: { type: String, required: true },
    required: { type: Boolean, default: false },
    error: { type: String, default: null },
});
</script>

<template>
    <div class="form-field">
        <label :for="id">{{ label }} <span v-if="required" aria-hidden="true">*</span></label>
        <slot
            :control="{
                id,
                class: 'az-control',
                'aria-required': required ? 'true' : null,
                'aria-invalid': error ? 'true' : null,
                'aria-describedby': error ? `${id}-err` : null,
            }"
        />
        <p :id="`${id}-err`" class="err" role="alert" :hidden="!error">{{ error }}</p>
    </div>
</template>

<style scoped>
.form-field {
    display: block;
    margin: 0 0 var(--space-3);
}
label {
    display: block;
    margin-bottom: 6px;
    font-size: var(--fs-kb-body);
}
.err {
    margin: 6px 0 0;
    font-size: var(--fs-kb-body);
    color: var(--danger);
}
</style>
