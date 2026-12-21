<script setup>
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import BaseDialog from './BaseDialog.vue';
import { ui } from '../lib/actions';

const FORMATS = ['ean_13', 'ean_8', 'upc_a', 'upc_e', 'code_128', 'code_39', 'code_93', 'itf', 'codabar', 'qr_code'];

const video = useTemplateRef('video');
const status = ref('جارٍ تشغيل الكاميرا…');
const typed = ref('');
let stream;
let timer;
let closed = false;

function finish(code) {
    const receive = ui.scan;
    ui.scan = null;
    if (code) receive?.(code);
}

/** Chrome reads barcodes itself. Other browsers (iPhone) load a library from this site. */
async function detector() {
    if ('BarcodeDetector' in window) {
        const supported = await window.BarcodeDetector.getSupportedFormats().catch(() => []);
        const formats = FORMATS.filter((format) => supported.includes(format));
        if (formats.length) return new window.BarcodeDetector({ formats });
    }
    if (!window.BarcodeDetectionAPI) {
        await new Promise((resolve, reject) => {
            const script = document.createElement('script');
            script.src = '/vendor/barcode/barcode-detector.js';
            script.onload = resolve;
            script.onerror = reject;
            document.head.append(script);
        });
    }
    const library = window.BarcodeDetectionAPI;
    library.prepareZXingModule({
        overrides: {
            locateFile: (path, prefix) => (path.endsWith('.wasm') ? '/vendor/barcode/zxing_reader.wasm' : prefix + path),
        },
    });
    return new library.BarcodeDetector({ formats: FORMATS });
}

async function look(reader) {
    if (closed) return;
    try {
        const [found] = await reader.detect(video.value);
        if (found?.rawValue) {
            navigator.vibrate?.(60);
            return finish(found.rawValue.trim());
        }
    } catch {
        // The picture was not ready: try the next one.
    }
    timer = setTimeout(look, 150, reader);
}

onMounted(async () => {
    try {
        stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
        if (closed) return stop();
        video.value.srcObject = stream;
        await video.value.play();
        const reader = await detector();
        status.value = 'وجّه الكاميرا إلى الباركود';
        look(reader);
    } catch (error) {
        status.value =
            error?.name === 'NotAllowedError'
                ? 'لم يُسمح باستخدام الكاميرا — اسمح بها من إعدادات المتصفح، أو اكتب الكود'
                : 'تعذّر تشغيل الكاميرا — اكتب الكود يدوياً';
    }
});

function stop() {
    stream?.getTracks().forEach((track) => track.stop());
}
onBeforeUnmount(() => {
    closed = true;
    clearTimeout(timer);
    stop();
});
</script>

<template>
    <BaseDialog title="امسح الباركود" @close="finish()">
        <div class="view">
            <video ref="video" playsinline muted></video>
            <span class="frame" aria-hidden="true"></span>
        </div>
        <form class="dlg-body" @submit.prevent="finish(typed.trim())">
            <p role="status">{{ status }}</p>
            <div class="in-row">
                <input v-model="typed" class="in" dir="ltr" autocomplete="off" placeholder="أو اكتب الكود يدوياً" aria-label="الكود" />
                <button type="submit" class="b">استخدم</button>
            </div>
        </form>
    </BaseDialog>
</template>

<style scoped>
.view {
    position: relative;
    aspect-ratio: 4 / 3;
    background: var(--ink);
}
video {
    width: 100%;
    height: 100%;
    object-fit: cover;
}
.frame {
    position: absolute;
    inset: 28% 12%;
    border: 2px solid var(--amber);
}
p {
    margin: 0;
}
</style>
