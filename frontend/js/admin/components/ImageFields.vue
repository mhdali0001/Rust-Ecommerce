<script setup>
import { computed, onBeforeUnmount, reactive, ref } from 'vue';
import AppIcon from './AppIcon.vue';
import { toast } from '../lib/actions';

/** The main picture and the extra ones. Large photos are made smaller here, before they are sent. */
const props = defineProps({
    product: { type: Object, default: null },
    gallery: { type: Array, required: true },
    max: { type: Number, required: true },
});
const form = defineModel({ type: Object, required: true });

const LIMIT = 1600;
const preview = ref(null);
const added = reactive([]);
const working = ref(false);

const shown = computed(() => preview.value ?? (form.value.remove_image ? null : (props.product?.full ?? null)));
const room = computed(() => props.max - props.gallery.length + form.value.remove_images.length - added.length);

/** Phone photos of 5 MB become about 300 KB. A file the browser cannot read is sent as it is. */
async function shrink(file) {
    try {
        const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
        const scale = Math.min(1, LIMIT / Math.max(bitmap.width, bitmap.height));
        if (scale === 1 && file.size < 600_000 && /jpeg|webp|png/.test(file.type)) return file;
        const canvas = document.createElement('canvas');
        canvas.width = Math.round(bitmap.width * scale);
        canvas.height = Math.round(bitmap.height * scale);
        const context = canvas.getContext('2d');
        context.fillStyle = '#fff';
        context.fillRect(0, 0, canvas.width, canvas.height);
        context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
        const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', 0.86));
        return blob ? new File([blob], 'photo.jpg', { type: 'image/jpeg' }) : file;
    } catch {
        return file;
    }
}
const release = (url) => url && URL.revokeObjectURL(url);

async function pickMain(event) {
    const [file] = event.target.files;
    event.target.value = '';
    if (!file) return;
    working.value = true;
    form.value.image = await shrink(file);
    form.value.remove_image = false;
    release(preview.value);
    preview.value = URL.createObjectURL(form.value.image);
    working.value = false;
}
function dropMain() {
    release(preview.value);
    preview.value = null;
    if (form.value.image) form.value.image = null;
    else form.value.remove_image = true;
}
async function pickExtra(event) {
    const files = [...event.target.files];
    event.target.value = '';
    if (files.length > room.value) toast({ type: 'err', msg: `يمكن إضافة ${props.max} صور كحد أقصى` });
    working.value = true;
    for (const file of files.slice(0, Math.max(0, room.value))) {
        const small = await shrink(file);
        added.push({ file: small, url: URL.createObjectURL(small) });
    }
    form.value.images = added.map((item) => item.file);
    working.value = false;
}
function dropExtra(index) {
    release(added.splice(index, 1)[0].url);
    form.value.images = added.map((item) => item.file);
}
function toggle(id) {
    const list = form.value.remove_images;
    form.value.remove_images = list.includes(id) ? list.filter((item) => item !== id) : [...list, id];
    if (form.value.main_image === id) form.value.main_image = '';
}
onBeforeUnmount(() => [preview.value, ...added.map((item) => item.url)].forEach(release));
</script>

<template>
    <div class="images" :aria-busy="working">
        <div class="main">
            <label class="frame">
                <img v-if="shown" :src="shown" alt="صورة المنتج" />
                <span v-else><AppIcon name="camera" /> أضف صورة</span>
                <input type="file" accept="image/*" class="visually-hidden" @change="pickMain" />
            </label>
            <div class="stack">
                <b>صورة المنتج</b>
                <small class="muted">من المعرض أو الكاميرا. تُصغَّر تلقائياً.</small>
                <label class="b sm">
                    <AppIcon name="camera" /> {{ shown ? 'تغيير الصورة' : 'اختر صورة' }}
                    <input type="file" accept="image/*" class="visually-hidden" @change="pickMain" />
                </label>
                <button v-if="shown" type="button" class="link" @click="dropMain">إزالة الصورة</button>
            </div>
        </div>

        <div class="f">
            <span class="label">صور إضافية <small class="muted">حتى {{ max }}، تظهر للزبون في صفحة المنتج</small></span>
            <ul>
                <li v-for="image in gallery" :key="image.id" :class="{ gone: form.remove_images.includes(image.id) }">
                    <img :src="image.thumb" alt="" loading="lazy" />
                    <button type="button" class="x" :aria-pressed="form.remove_images.includes(image.id)" :aria-label="form.remove_images.includes(image.id) ? 'إبقاء الصورة' : 'حذف الصورة عند الحفظ'" @click="toggle(image.id)">
                        <AppIcon :name="form.remove_images.includes(image.id) ? 'undo' : 'x'" />
                    </button>
                    <label v-if="!form.remove_images.includes(image.id)"><input v-model="form.main_image" type="radio" name="main_image" :value="image.id" /> رئيسية</label>
                </li>
                <li v-for="(image, index) in added" :key="image.url">
                    <img :src="image.url" alt="" />
                    <button type="button" class="x" aria-label="إزالة الصورة" @click="dropExtra(index)"><AppIcon name="x" /></button>
                </li>
                <li v-if="room > 0" class="add">
                    <label>
                        <AppIcon name="plus" /><span class="visually-hidden">أضف صوراً</span>
                        <input type="file" accept="image/*" multiple class="visually-hidden" @change="pickExtra" />
                    </label>
                </li>
            </ul>
        </div>
    </div>
</template>

<style scoped>
.images {
    display: grid;
    gap: var(--space-3);
}
.main {
    display: grid;
    grid-template-columns: 132px 1fr;
    gap: var(--space-3);
    align-items: center;
}
.main .stack {
    justify-items: start;
    gap: 6px;
}
.frame {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    border: 1px solid var(--line-strong);
    background: var(--paper);
    cursor: pointer;
}
.frame span {
    display: grid;
    justify-items: center;
    gap: 6px;
    color: var(--ink-muted);
    font-size: 13px;
}
img {
    width: 100%;
    height: 100%;
    object-fit: cover;
}
label:focus-within {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
}
ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
}
li {
    position: relative;
    aspect-ratio: 1;
    overflow: hidden;
    border: 1px solid var(--line);
    background: var(--paper);
}
li.gone img {
    opacity: 0.25;
}
li > label {
    position: absolute;
    inset-inline: 0;
    inset-block-end: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 3px 6px;
    background: rgba(250, 247, 242, 0.92);
    font-size: 12px;
    cursor: pointer;
}
li > label input {
    margin: 0;
    accent-color: var(--oud);
}
.x {
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    background: var(--ink);
    color: var(--ham);
    cursor: pointer;
}
.x .i {
    width: 16px;
    height: 16px;
}
.add {
    border-style: dashed;
    border-color: var(--line-strong);
}
.add label {
    position: static;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    padding: 0;
    background: none;
}
</style>
