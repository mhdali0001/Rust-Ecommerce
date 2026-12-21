import { reactive, ref } from 'vue';
import { track } from '../lib/analytics';

const MIN_FILL_TIME = 3000;

const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/;
const PHONE = /^\+?[0-9 ()-]{7,20}$/;

export const isFilled = (value) => value.trim() !== '';
export const isAccepted = (value) => value === true;
export const isPhone = (value) => PHONE.test(value.trim()) && value.replace(/\D/g, '').length >= 7;
export const isEmailOrPhone = (value) => EMAIL.test(value.trim()) || isPhone(value);

const clone = (value) => JSON.parse(JSON.stringify(value));

/**
 * State, validation and sending for the contact page forms.
 *
 * type      'message' | 'appointment': the endpoint is /forms/{type}
 * enabled   false shows messages.disabled instead of sending (FORMS_ENABLED in .env)
 * initial   start values; `website` is the hidden field that only bots fill in
 * rules     { field: { valid, error, id } } in the order the fields appear
 * messages  { sending, success, general, spam, disabled }
 * payload   (values) => the fields to send
 */
export function useSiteForm({ type, enabled, locale, initial, rules, messages, payload }) {
    const values = reactive(clone(initial));
    const touched = reactive({});
    const sending = ref(false);
    const status = ref(null);
    const shownAt = Date.now();

    const errorOf = (field) => (touched[field] && !rules[field].valid(values[field]) ? rules[field].error : null);

    const touch = (field) => {
        touched[field] = true;
    };

    function reset() {
        Object.assign(values, clone(initial));
        Object.keys(touched).forEach((field) => delete touched[field]);
    }

    async function post(elapsed) {
        const response = await fetch(`/forms/${type}`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
            body: JSON.stringify({ ...payload(values), consent: true, website: '', elapsed }),
        });
        const result = await response.json().catch(() => ({}));

        return { ok: response.ok && result.ok === true, error: result.error };
    }

    async function submit() {
        Object.keys(rules).forEach(touch);
        const invalid = Object.keys(rules).find((field) => !rules[field].valid(values[field]));
        if (invalid) {
            document.getElementById(rules[invalid].id)?.focus();
            return;
        }

        const succeed = () => {
            status.value = { kind: 'ok', text: messages.success };
            reset();
        };
        const fail = (text) => {
            status.value = { kind: 'fail', text };
        };

        const elapsed = Date.now() - shownAt;
        if (isFilled(values.website)) return succeed();
        if (elapsed < MIN_FILL_TIME) return fail(messages.spam);
        if (!enabled) return fail(messages.disabled);

        sending.value = true;
        status.value = { kind: 'wait', text: messages.sending };
        try {
            const { ok, error } = await post(elapsed);
            if (ok) {
                track(type === 'appointment' ? 'appointment_submit' : 'contact_submit', { lang: locale });
                succeed();
            } else {
                fail(messages[error] ?? messages.general);
            }
        } catch {
            fail(messages.general);
        } finally {
            sending.value = false;
        }
    }

    return { values, sending, status, errorOf, touch, submit };
}
