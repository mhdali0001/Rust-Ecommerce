<script setup>
import { ref } from 'vue';
import { useForm } from '@inertiajs/vue3';
import BrandSeal from '../../components/BrandSeal.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps({
    /** First run: there is no password yet. */
    setup: { type: Boolean, required: true },
    next: { type: String, required: true },
    error: { type: String, default: null },
});

const visible = ref(false);
const form = useForm({ password: '', confirm: '', remember: true, next: props.next });
const submit = () => form.post('/admin/login', { onFinish: () => form.reset('password', 'confirm') });
</script>

<template>
    <main>
        <section class="brand"><BrandSeal /></section>
        <form @submit.prevent="submit">
            <h1>{{ setup ? 'إنشاء كلمة المرور' : 'لوحة التحكم' }}</h1>
            <p class="muted">
                {{ setup ? 'أول تشغيل: اختر كلمة مرور تحمي اللوحة. ستحتاجها في كل دخول.' : 'أدخل كلمة المرور للمتابعة.' }}
            </p>
            <p v-if="error" class="error" role="alert"><AppIcon name="alert" /> {{ error }}</p>

            <div class="f">
                <label for="password">كلمة المرور</label>
                <div class="in-row">
                    <input
                        id="password"
                        v-model="form.password"
                        class="in"
                        dir="ltr"
                        :type="visible ? 'text' : 'password'"
                        :minlength="setup ? 8 : null"
                        :autocomplete="setup ? 'new-password' : 'current-password'"
                        required
                        autofocus
                    />
                    <button type="button" class="b icon" :aria-label="visible ? 'إخفاء كلمة المرور' : 'إظهار كلمة المرور'" @click="visible = !visible">
                        <AppIcon name="eye" />
                    </button>
                </div>
                <small v-if="setup">8 أحرف على الأقل</small>
            </div>
            <div v-if="setup" class="f">
                <label for="confirm">تأكيد كلمة المرور</label>
                <input id="confirm" v-model="form.confirm" class="in" dir="ltr" :type="visible ? 'text' : 'password'" autocomplete="new-password" required />
            </div>
            <label class="check"><input v-model="form.remember" type="checkbox" /> تذكّرني على هذا الجهاز 30 يوماً</label>
            <button type="submit" class="b primary block" :disabled="form.processing">{{ setup ? 'حفظ والدخول' : 'دخول' }}</button>

            <details v-if="!setup" class="more">
                <summary>نسيت كلمة المرور؟</summary>
                <p class="muted">
                    احذف السطر <code dir="ltr">admin_password</code> من جدول <code dir="ltr">settings</code> في قاعدة البيانات، ثم افتح هذه الصفحة لتختار كلمة جديدة.
                </p>
            </details>
        </form>
    </main>
</template>

<style scoped>
main {
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 100dvh;
}
.brand {
    display: grid;
    place-items: center;
    padding: var(--space-5);
    background: var(--oud);
    color: var(--ham);
}
.brand :deep(svg) {
    width: 96px;
    height: auto;
}
form {
    display: grid;
    align-content: center;
    gap: var(--space-2);
    box-sizing: border-box;
    width: 100%;
    max-width: 440px;
    margin: 0 auto;
    padding: var(--space-4) var(--space-3);
}
h1 {
    font-family: inherit;
    font-size: 28px;
    font-weight: 600;
}
p {
    margin: 0;
}
.error {
    display: flex;
    gap: 10px;
    padding: 12px 16px;
    border-inline-start: 3px solid var(--danger);
    background: var(--gul-soft);
}
.error .i {
    margin-top: 2px;
    color: var(--danger);
}
@media (min-width: 900px) {
    main {
        grid-template-rows: 1fr;
        grid-template-columns: 1fr 1.2fr;
    }
    .brand :deep(svg) {
        width: 160px;
    }
}
</style>
