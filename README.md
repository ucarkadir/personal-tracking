# Kişisel Aktivite ve Alışkanlık Takip Uygulaması – Rust Full-Stack

Modern, yüksek performanslı, mobil uyumlu ve **0 TL aylık maliyetle** yayınlanabilen kişisel aktivite ve alışkanlık takip web uygulaması.

---

## 🛠️ Teknoloji Yığını

- **Backend:** Rust, Axum, Tokio, MongoDB Rust Driver (Async), Serde, JSON Web Tokens (JWT), BCrypt, Tracing.
- **Frontend:** Rust, Leptos (WebAssembly / WASM), Trunk, Modern Responsive CSS (Light & Dark Theme).
- **Veritabanı:** MongoDB Atlas (`personal-cluster`, veritabanı: `personal_tracking`, koleksiyon: `activities`, `habits`, `users`, `settings`).
- **Ortak Modül (`shared`):** Backend ve Frontend arasında ortak veri transfer nesneleri (DTOs), modeller ve hibrit puanlama hesaplamaları.

---

## 📸 Ekranlar ve Tasarım Yaklaşımı

1. **Dashboard:**
   - Günlük ilerleme yüzdesi (Halka SVG gösterge), aktif alışkanlık sayısı, tamamlanan ve kalan görev kartları.
   - Pozitif ve negatif alışkanlık kontrol listesi (tek tıkla tamamlama, streak sayaçları).
   - Zaman çizelgesi gelişim eğrisi ve son aktiviteler listesi.
2. **Günlük Kayıt (7 Günlük Matris):**
   - Son 7 günün alışkanlıklar tablosu. Hücreye tıklayarak hızlı aktivite süresi ve tamamlama durumu güncelleme.
   - 7 günlük toplam çalışma süreleri.
3. **Aylık Matris & Analiz:**
   - 1–31 gün bazında alışkanlık devamlılık tablosu (Tamamlandı ✔️, Kaçırıldı ❌).
   - Alışkanlık hedef başarı oranları ve aylık istikrar oranları.
4. **Aktivite Geçmişi & Yıllık Katkı Haritası (Heatmap):**
   - GitHub tarzı 365 günlük aktivite yoğunluk haritası.
   - Seri (streak) istatistikleri, başarı oranı ve kayıt filtreleme/silme (onay mekanizmasıyla).
5. **Ayarlar:**
   - Alışkanlık ekleme ve silme yönetimi.
   - Hibrit puanlama katsayıları (`Genel Puan = (Kişisel Puan × W1) + (ChatGPT Puanı × W2)`).

---

## 📁 Proje Klasör Yapısı (Cargo Workspace)

```text
personal-tracking/
├── Cargo.toml                    # Workspace konfigürasyonu
├── Dockerfile                    # Render Free için optimize edilmiş container tanımı
├── .env                          # Gizli ortam değişkenleri (Git'e eklenmez)
├── .env.example                  # Ortam değişkenleri şablonu
│
├── shared/                       # Backend ve Frontend ortak modelleri
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── models.rs             # Activity, Habit, DashboardSummary, Auth DTOs
│       └── scoring.rs            # Hibrit puanlama formülü ve birim testleri
│
├── backend/                      # Axum REST API
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── config.rs             # Ortam değişkeni yöneticisi
│       ├── database.rs           # MongoDB bağlantısı, indeksleme ve ilk tohumlama
│       ├── middleware/auth.rs    # JWT yetkilendirme extractor'ı
│       └── routes/               # activities, habits, analytics, settings, auth
│
└── frontend/                     # Leptos (CSR / WebAssembly)
    ├── Cargo.toml
    ├── index.html                # Trunk HTML entry point
    ├── Trunk.toml                # Trunk build ve development server ayarları
    ├── assets/
    │   ├── images/               # Kullanıcıya özel görseller (Placeholder)
    │   └── styles/main.css       # Tasarım mockuplarına birebir uyumlu stil sistemi
    └── src/
        ├── main.rs
        ├── app.rs                # Ana uygulama yönlendiricisi ve düzeni
        ├── api.rs                # Backend REST API istemcisi
        ├── components/           # Sidebar, Header, ProgressRing, Modal
        └── pages/                # Dashboard, DailyLog, MonthlyMatrix, History, Settings, Login
```

---

## 🚀 Yerel Geliştirme (Local Development)

### 1. Ortam Değişkenleri
`.env.example` dosyasını `.env` olarak kopyalayın ve MongoDB Atlas bağlantı dizesini ekleyin:
```bash
cp .env.example .env
```

### 2. Backend'i Başlatma
```bash
# Terminal 1: Backend sunucusu (http://127.0.0.1:8080)
cargo run --bin backend
```

### 3. Frontend'i Başlatma
```bash
# Terminal 2: Leptos WASM geliştirme sunucusu (http://127.0.0.1:3000)
cd frontend
trunk serve
```
Uygulamayı tarayıcınızda açın: `http://127.0.0.1:3000`

---

## ☁️ 0 TL Maliyetle Dağıtım (Deployment)

### 1. Backend (Render Free Web Service)
- **Tür:** Web Service
- **Build / Environment:** Docker
- **Repository:** GitHub reponuzu bağlayın. Root dizindeki `Dockerfile`'ı kullanacaktır.
- **Environment Variables:**
  - `MONGODB_URI`: MongoDB Atlas bağlantı cümleniz
  - `MONGODB_DB_NAME`: `personal_tracking`
  - `JWT_SECRET`: Güçlü rastgele bir anahtar (min 32 karakter)
  - `ADMIN_USERNAME`: İstediğiniz yönetici kullanıcı adı
  - `ADMIN_PASSWORD`: İlk giriş parolanız
  - `PORT`: `8080` (veya Render varsayılanı)

> **Soğuk Başlangıç (Cold Start) Koruması:** Render Free servisleri 15 dakika işlem yapılmadığında uykuya geçer. Frontend içerisinde yer alan uyanma kontrol mekanizması sayesinde kullanıcıya zarif bir *"Sunucu uykudan uyanıyor..."* mesajı gösterilir ve arka planda bağlantı kurulduğunda veriler otomatik yüklenir.

### 2. Frontend (Cloudflare Pages)
- **Tür:** Cloudflare Pages (Direct Upload veya Git entegrasyonu)
- **Build Command:** `curl -sL https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-aarch64-apple-darwin.tar.gz | tar -xz && ./trunk build --release` (veya yerel `trunk build --release` sonrası `frontend/dist/` klasörünün yüklenmesi)
- **Output Directory:** `frontend/dist`
- **Maliyet:** 0 TL (Sınırsız trafik, Cloudflare Edge CDN)

---

## 🔒 Güvenlik Notları
- Tüm API uç noktaları (`/api/health` ve `/api/auth/login` hariç) **Bearer JWT** doğrulaması gerektirir.
- Parolalar **BCrypt** hashleme algoritması ile veritabanında saklanır.
- Frontend doğrudan MongoDB ile iletişim kurmaz; tüm istekler Axum backend üzerinden doğrulanarak işlenir.
- `isSample: true` ve `excludeFromAnalytics: true` olan kayıtlar analiz ve istatistik sorgularına dahil edilmez.
