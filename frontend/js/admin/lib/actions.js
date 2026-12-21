import { reactive } from 'vue';
import { router, usePage } from '@inertiajs/vue3';

/** Dialogs and messages that live in the layout and can be opened from any page. */
export const ui = reactive({
    /** { type, product } while the stock movement dialog is open. */
    move: null,
    /** { text, label, danger, resolve } while a question is open. */
    confirm: null,
    /** { src, name } while a picture is shown large. */
    picture: null,
    /** The function that receives the scanned code. */
    scan: null,
    search: false,
    menu: false,
    busy: false,
    toasts: [],
});

export const openMove = (type, product = null) => (ui.move = { type, product });

/** Asks before something that is hard to reverse. Resolves to true or false. */
export const ask = (text, { label = 'متابعة', danger = false } = {}) =>
    new Promise((resolve) => (ui.confirm = { text, label, danger, resolve }));

let toastId = 0;
export function toast(message) {
    const item = { id: ++toastId, type: 'ok', ...message };
    ui.toasts.push(item);
    // Errors and messages with a button need more time.
    setTimeout(() => dismiss(item.id), item.type === 'err' || item.undo || item.link ? 9000 : 4500);
}
export const dismiss = (id) => (ui.toasts = ui.toasts.filter((item) => item.id !== id));

/**
 * Runs a dashboard action on the server. The page is then read again, with a message.
 * Resolves to true when it worked. The form keeps what was typed when it did not.
 */
export function act(action, data = {}, { back, confirm, ...question } = {}) {
    if (ui.busy) return Promise.resolve(false);
    const send = () =>
        new Promise((resolve) => {
            if (!navigator.onLine) {
                toast({ type: 'err', msg: 'لا يوجد اتصال بالإنترنت — لم يُحفظ شيء' });
                return resolve(false);
            }
            ui.busy = true;
            let worked = false;
            router.post(
                `/admin/do/${action}`,
                { ...data, _back: back ?? usePage().url },
                {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: (page) => (worked = !page.props.flash?.some((message) => message.type === 'err')),
                    onFinish: () => {
                        ui.busy = false;
                        resolve(worked);
                    },
                },
            );
        });
    return confirm ? ask(confirm, question).then((yes) => yes && send()) : send();
}

/** Asks the server something without leaving the page. */
export async function api(path, data) {
    try {
        const response = await fetch(`/admin/api/${path}`, {
            method: data ? 'POST' : 'GET',
            headers: { 'Content-Type': 'application/json', 'X-Requested-With': 'fetch' },
            body: data ? JSON.stringify(data) : undefined,
        });
        if (response.status === 401) {
            window.location.href = '/admin/login';
            return null;
        }
        return await response.json();
    } catch {
        return { ok: false, msg: 'تعذّر الاتصال — تحقق من الإنترنت' };
    }
}

/** Moves to the same page with other filters. Empty ones are left out of the address. */
export function filter(path, values) {
    const query = Object.fromEntries(Object.entries(values).filter(([, value]) => value !== '' && value != null));
    router.get(path, query, { preserveState: true, preserveScroll: true, replace: true });
}
