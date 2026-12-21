import { computed, reactive, toRefs } from 'vue';
import { money } from '../lib/shop';

const KEY = 'aromenza-cart';
const MAX_QTY = 99;
/** WhatsApp may refuse to open a very long link, so big orders list products without their addresses. */
const MAX_WITH_LINKS = 6;

// One cart for the whole visit. It is read from the device after the first paint, so the HTML
// from the server and the first render match.
const state = reactive({ lines: [], note: '', open: false, notice: '' });
let loaded = false;
let noticeTimer;

function read(json) {
    try {
        const lines = JSON.parse(json);
        return Array.isArray(lines) ? lines.filter((line) => line?.id && line.qty > 0) : [];
    } catch {
        return [];
    }
}

function save() {
    try {
        localStorage.setItem(KEY, JSON.stringify(state.lines));
    } catch {
        // Private browsing: the cart then lasts as long as the page.
    }
}

function load() {
    if (loaded) return;
    loaded = true;
    try {
        state.lines = read(localStorage.getItem(KEY));
    } catch {
        // Storage is blocked.
    }
    // The cart changed in another tab.
    window.addEventListener('storage', (event) => {
        if (event.key === KEY) state.lines = read(event.newValue);
    });
}

function notify(text) {
    state.notice = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (state.notice = ''), 2400);
}

function add(product) {
    const line = state.lines.find((item) => item.id === product.id);
    if (line) {
        line.qty = Math.min(MAX_QTY, line.qty + 1);
        // The name or price may have changed since it was added.
        Object.assign(line, { name: product.name, price: product.price });
    } else {
        const { id, name, price, thumb, path } = product;
        state.lines.push({ id, name, price, thumb, path, qty: 1 });
    }
    save();
}

function change(id, by) {
    const line = state.lines.find((item) => item.id === id);
    if (!line) return;
    line.qty = Math.min(MAX_QTY, line.qty + by);
    if (line.qty < 1) remove(id);
    else save();
}

function remove(id) {
    state.lines = state.lines.filter((line) => line.id !== id);
    save();
}

function clear() {
    state.lines = [];
    state.note = '';
    save();
}

/** The order as text, ready for WhatsApp. */
function message(texts, currency) {
    const withLinks = state.lines.length <= MAX_WITH_LINKS;
    const rows = state.lines.map((line, index) => {
        const price = line.price > 0 ? money(line.price * line.qty, currency) : texts.askPrice;
        const link = withLinks ? `\n   ${window.location.origin}${line.path}` : '';
        return `${index + 1}. ${line.name} × ${line.qty} — ${price}${link}`;
    });
    const note = state.note.trim();
    return [
        texts.order,
        ...rows,
        '',
        `${texts.total}: ${money(total.value, currency)}${asks.value ? ` ${texts.plusAsk}` : ''}`,
        ...(note ? [`${texts.note}: ${note}`] : []),
    ].join('\n');
}

const count = computed(() => state.lines.reduce((sum, line) => sum + line.qty, 0));
const total = computed(() => state.lines.reduce((sum, line) => sum + (line.price > 0 ? line.price * line.qty : 0), 0));
/** Some products have no price yet. */
const asks = computed(() => state.lines.some((line) => !(line.price > 0)));

export function useCart() {
    return { ...toRefs(state), count, total, asks, load, add, change, remove, clear, notify, message };
}

/** A WhatsApp message about one product. */
export function productMessage(texts, product, available) {
    const price = product.priceText ? ` (${product.priceText})` : '';
    return `${available ? texts.order : texts.ask}\n${product.name}${price}\n${product.url}`;
}
