

-- ---------------------------------------------------------------------
-- الإعدادات (اسم المحل، العملة، كلمة المرور، رقم إصدار البنية ...)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `settings` (
    `name`  VARCHAR(50) NOT NULL PRIMARY KEY,
    `value` TEXT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- المقرّات / المستودعات
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `locations` (
    `id`   INT UNSIGNED NOT NULL PRIMARY KEY,
    `name` VARCHAR(60) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- المنتجات
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `products` (
    `id`          INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `name`        VARCHAR(150) NOT NULL,
    `code`        VARCHAR(60) NULL,
    `category`    VARCHAR(60) NULL,
    `brand`       VARCHAR(80) NULL,               -- العلامة التجارية (اختيارية، لـ Google)
    `price`       DECIMAL(12,2) NOT NULL DEFAULT 0,
    `cost`        DECIMAL(12,2) NULL,              -- تكلفة قديمة بالعملة المحلية (قبل اعتماد الدولار)
    `cost_usd`    DECIMAL(12,2) NULL,              -- تكلفة القطعة بالدولار
    `min_qty`     INT UNSIGNED NOT NULL DEFAULT 0,
    `image`       VARCHAR(100) NULL,               -- اسم الملف فقط — الملفات في uploads/products
    `description` TEXT NULL,
    `occasions`   VARCHAR(255) NULL,               -- مناسبات الهدية (عيد ميلاد، تخرج…) مفصولة بفاصلة
    `is_public`   TINYINT(1) NOT NULL DEFAULT 1,   -- يظهر في واجهة الزبائن
    `archived_at` DATETIME NULL,                   -- مؤرشف (NULL = نشط): مخفي من المتجر والقوائم، وتاريخه محفوظ
    `featured_at` DATETIME NULL,                   -- «الأكثر رواجاً»: يظهر أولاً في المتجر (NULL = عادي)
    `created_at`  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_products_code` (`code`),
    KEY `idx_products_category` (`category`),
    KEY `idx_products_archived` (`archived_at`),
    KEY `idx_products_featured` (`featured_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- الكمية الحالية لكل منتج في كل مقر
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `stock` (
    `product_id`  INT UNSIGNED NOT NULL,
    `location_id` INT UNSIGNED NOT NULL,
    `qty`         INT NOT NULL DEFAULT 0,
    PRIMARY KEY (`product_id`, `location_id`),
    CONSTRAINT `fk_stock_product`  FOREIGN KEY (`product_id`)  REFERENCES `products`(`id`)  ON DELETE CASCADE,
    CONSTRAINT `fk_stock_location` FOREIGN KEY (`location_id`) REFERENCES `locations`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- حركات المخزون (إدخال، إخراج، نقل، جرد)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `movements` (
    `id`         INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `product_id` INT UNSIGNED NOT NULL,
    `type`       ENUM('in','out','transfer','adjust') NOT NULL,
    `from_loc`   INT UNSIGNED NULL,
    `to_loc`     INT UNSIGNED NULL,
    `qty`        INT NOT NULL COMMENT 'في الجرد: الفرق (موجب أو سالب)',
    `note`       VARCHAR(255) NULL,
    `invoice_id` INT UNSIGNED NULL,
    `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    KEY `idx_mov_created` (`created_at`),
    KEY `idx_mov_product` (`product_id`, `id`),
    KEY `idx_mov_invoice` (`invoice_id`),
    CONSTRAINT `fk_mov_product` FOREIGN KEY (`product_id`) REFERENCES `products`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- الفواتير
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `invoices` (
    `id`           INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `location_id`  INT UNSIGNED NOT NULL,
    `customer`     VARCHAR(100) NULL,
    `phone`        VARCHAR(30) NULL,
    `subtotal`     DECIMAL(12,2) NOT NULL DEFAULT 0,
    `discount`     DECIMAL(12,2) NOT NULL DEFAULT 0,
    `total`        DECIMAL(12,2) NOT NULL DEFAULT 0,
    `usd_rate`     DECIMAL(14,4) NULL,             -- سعر الدولار يوم البيع
    `note`         VARCHAR(255) NULL,
    `status`       ENUM('paid','cancelled') NOT NULL DEFAULT 'paid',
    `created_at`   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `cancelled_at` DATETIME NULL,
    KEY `idx_inv_created` (`created_at`),
    KEY `idx_inv_status` (`status`, `created_at`),
    CONSTRAINT `fk_inv_location` FOREIGN KEY (`location_id`) REFERENCES `locations`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- بنود الفاتورة — اسم المنتج وكوده وتكلفته محفوظة في الفاتورة،
-- فتبقى الفاتورة سليمة حتى لو حُذف المنتج أو تغيّر سعره لاحقاً
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `invoice_items` (
    `id`           INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `invoice_id`   INT UNSIGNED NOT NULL,
    `product_id`   INT UNSIGNED NULL,
    `product_name` VARCHAR(150) NOT NULL,
    `product_code` VARCHAR(60) NULL,
    `qty`          INT UNSIGNED NOT NULL,
    `price`        DECIMAL(12,2) NOT NULL,
    `cost`         DECIMAL(12,2) NULL,             -- تكلفة القطعة بعملة المتجر يوم البيع
    `cost_usd`     DECIMAL(12,2) NULL,
    `total`        DECIMAL(12,2) NOT NULL,
    KEY `idx_items_invoice` (`invoice_id`),
    CONSTRAINT `fk_items_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices`(`id`) ON DELETE CASCADE,
    CONSTRAINT `fk_items_product` FOREIGN KEY (`product_id`) REFERENCES `products`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- محاولات الدخول الخاطئة (للحماية من التخمين)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `login_attempts` (
    `id`         INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `ip`         VARCHAR(45) NOT NULL,
    `created_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    KEY `idx_login_ip` (`ip`, `created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- المصاريف (إيجار، رواتب، كهرباء…) — تُطرح من الربح في تقرير الأرباح
-- amount بعملة المتجر دائماً؛ المصروف المدخل بالدولار يحفظ مبلغه الأصلي وسعر الصرف يومها
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `expenses` (
    `id`          INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `spent_on`    DATE NOT NULL,
    `category`    VARCHAR(60) NOT NULL,
    `amount`      DECIMAL(14,2) NOT NULL,
    `amount_usd`  DECIMAL(12,2) NULL,
    `usd_rate`    DECIMAL(14,4) NULL,
    `location_id` INT UNSIGNED NULL,               -- NULL = مصروف عام للمحل كله
    `note`        VARCHAR(255) NULL,
    `created_at`  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    KEY `idx_exp_date` (`spent_on`),
    KEY `idx_exp_cat` (`category`),
    CONSTRAINT `fk_exp_location` FOREIGN KEY (`location_id`) REFERENCES `locations`(`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- تقييمات الزبائن — تظهر في المتجر وفي Google (aggregateRating) بعد الموافقة فقط
-- ip_hash: بصمة مشفّرة لعنوان الزبون للحد من التكرار، لا يُخزَّن العنوان نفسه
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `reviews` (
    `id`          INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `product_id`  INT UNSIGNED NOT NULL,
    `name`        VARCHAR(60) NOT NULL,
    `rating`      TINYINT UNSIGNED NOT NULL,       -- 1 إلى 5
    `comment`     VARCHAR(1000) NULL,
    `status`      ENUM('pending','approved') NOT NULL DEFAULT 'pending',
    `ip_hash`     CHAR(16) NULL,
    `created_at`  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `approved_at` DATETIME NULL,
    KEY `idx_rev_product` (`product_id`, `status`),
    KEY `idx_rev_status` (`status`, `created_at`),
    KEY `idx_rev_ip` (`ip_hash`, `created_at`),
    CONSTRAINT `fk_rev_product` FOREIGN KEY (`product_id`) REFERENCES `products`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- صور إضافية للمنتج (الصورة الرئيسية في products.image) — الملفات في uploads/products
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `product_images` (
    `id`          INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `product_id`  INT UNSIGNED NOT NULL,
    `file`        VARCHAR(100) NOT NULL,
    `sort`        SMALLINT UNSIGNED NOT NULL DEFAULT 0,
    `created_at`  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    KEY `idx_img_product` (`product_id`, `sort`),
    CONSTRAINT `fk_img_product` FOREIGN KEY (`product_id`) REFERENCES `products`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- الشحن مع BoxyGo — شحنة لكل فاتورة (pending = أُرسلت ولم يصل تأكيد BoxyGo بعد، active = قُبلت وأُنشئت فاتورتها)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS `shipments` (
    `id`               INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `invoice_id`       INT UNSIGNED NULL,
    `reference`        VARCHAR(100) NOT NULL,
    `serial`           VARCHAR(255) NOT NULL,
    `state`            ENUM('pending','active') NOT NULL DEFAULT 'pending',
    `order_number`     VARCHAR(40) NULL,
    `order_status`     VARCHAR(30) NULL,
    `delivery_status`  VARCHAR(30) NULL,
    `delivery_label`   VARCHAR(120) NULL,
    `return_status`    VARCHAR(30) NULL,
    `return_label`     VARCHAR(120) NULL,
    `outcome`          VARCHAR(30) NULL,
    `receiver_name`    VARCHAR(120) NOT NULL,
    `receiver_phone`   VARCHAR(20) NOT NULL,
    `receiver_address` VARCHAR(500) NOT NULL,
    `lat`              DECIMAL(9,6) NOT NULL,
    `lng`              DECIMAL(9,6) NOT NULL,
    `size`             VARCHAR(30) NOT NULL,
    `cod_amount`       DECIMAL(14,2) NOT NULL DEFAULT 0,
    `fee_payer`        ENUM('sender','receiver') NOT NULL,
    `fees_total`       DECIMAL(14,2) NULL,
    `cod_collected`    DECIMAL(14,2) NULL,
    `errors`           TEXT NULL,
    `location_id`      INT UNSIGNED NULL,
    `cart`             TEXT NULL,
    `request`          MEDIUMTEXT NULL,
    `data`             MEDIUMTEXT NULL,
    `last_sequence`    INT UNSIGNED NOT NULL DEFAULT 0,
    `bx_updated_at`    VARCHAR(40) NULL,
    `created_at`       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at`       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_ship_ref` (`reference`),
    UNIQUE KEY `uq_ship_invoice` (`invoice_id`),
    KEY `idx_ship_created` (`created_at`),
    CONSTRAINT `fk_ship_invoice` FOREIGN KEY (`invoice_id`) REFERENCES `invoices`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ويبهوكات BoxyGo المطبّقة — حتى لا يُطبَّق الويبهوك نفسه مرتين عند إعادة الإرسال
CREATE TABLE IF NOT EXISTS `boxygo_deliveries` (
    `delivery_id` VARCHAR(64) NOT NULL PRIMARY KEY,
    `received_at` DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    KEY `idx_bxd_time` (`received_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ---------------------------------------------------------------------
-- البيانات الأولية
-- ---------------------------------------------------------------------
INSERT IGNORE INTO `locations` (`id`, `name`) VALUES
    (1, 'المقر الرئيسي'),
    (2, 'المقر الثاني');

