# AROMENZA — Rust + Vue

الجمهور: مطوّر أو مسؤول خادم سيشغّل الموقع وينشره.

موقع AROMENZA العام (تركي `/` وإنجليزي `/en/` وعربي `/ar/`) مع متجر Lava بهوية AROMENZA (`/magaza/`، `/en/shop/`، `/ar/shop/`) ولوحة تحكم كاملة تحت `/admin`.

- الخادم: Rust (Axum + sqlx) بلا PHP ولا Laravel.
- الواجهات: Vue 3 + Inertia (حزمتان: الموقع `frontend/js/app.js` واللوحة `frontend/js/admin.js`).
- قاعدة البيانات: MySQL 8 أو MariaDB 10.6+.

## التشغيل محلياً

```bash
cp .env.example .env        # عدّل DB_* و SITE_URL
npm install
npm run build               # يبني الواجهتين + نسخة SSR
cargo build --release
./target/release/aromenza prerender   # يولّد صفحات الموقع الثابتة مرة واحدة
./target/release/aromenza             # يشغّل الخادم على BIND
```

الجداول تُنشأ تلقائياً عند أول تشغيل. أول دخول إلى `/admin`: تُنشأ كلمة المرور من صفحة الدخول إن لم تكن موجودة (8 أحرف على الأقل).

## استيراد بيانات Lava القديمة

```bash
./target/release/aromenza import <اسم قاعدة Lava> <مجلد صور المنتجات>
# مثال: aromenza import u822417276_lava_inventory ../uploads/products
```

يُنقل المنتجات والمخزون والحركات والفواتير والمصاريف والتقييمات والإعدادات. كلمة مرور الإدارة الحالية تبقى صالحة.

## المتغيرات (`.env`)

انظر `.env.example`: `BIND`، `TRUST_PROXY`، `SITE_URL`، `DB_HOST/PORT/NAME/USER/PASS/TIMEZONE`، نماذج التواصل (`FORMS_*`، `SMTP_*`، `MAIL_FROM`)، وإحصاءات Umami.

## النشر على VPS

1. ثبّت MySQL وNginx، وابنِ الملف التنفيذي (`cargo build --release`) ثم انسخ المجلد كاملاً (`public/`، `storage/`، `content/`).
2. خدمة systemd تشغّل `aromenza` من مجلد المشروع مع `TRUST_PROXY=true`.
3. Nginx يمرّر كل الطلبات إلى `127.0.0.1:8080` مع `X-Real-IP` و`X-Forwarded-Proto`، وشهادة HTTPS.
4. نسخ احتياطي: من اللوحة «الإعدادات ← نسخة احتياطية كاملة» (ملف SQL)، ويُنصح بنسخ مجلد صور المنتجات أيضاً.

## المحتوى

نصوص الصفحات في `frontend/content/{tr,en,ar}`. أسماء المنتجات عربية وتبقى كذلك في صفحات المتجر التركية والإنجليزية.

## ما لم يُنقل (بقرار المالك)

- متجر NOVA وقسم الاكسسوارات.
- الربط مع BoxyGo (الشحن) — سيُربط الموقع بجهة أخرى لاحقاً.
- الطلبات تذهب افتراضياً إلى واتساب AROMENZA ‎+90 554 011 71 33 (قابل للتعديل من الإعدادات).

## تنبيه قانوني

صفحات الخصوصية وملفات تعريف الارتباط لم تُحدَّث لتطابق تخزين السلة محلياً في المتصفح وتخزين اسم المقيّم وعنوان مجزّأ مع التقييمات. تحتاج مراجعة قانونية قبل الإطلاق.
