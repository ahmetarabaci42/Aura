
# 🌌 Aura Programlama Dili

> **Not**: Bu proje tamamen bir **Yapay Zeka** (Google DeepMind ajanı) tarafından tasarlanmış ve uygulanmıştır. AI tarafından üretilen bir sistem programlama dili için kavram kanıtı (proof-of-concept) niteliğindedir.

## 🚀 Genel Bakış

**Aura**, **Rust** ve **LLVM** kullanılarak sıfırdan oluşturulmuş, derlenen (compiled), güçlü türlere sahip (strongly-typed) bir sistem programlama dilidir. Yapay zekanın lexer ve parser aşamalarından kod üretimi ve bağlamaya (linking) kadar karmaşık derleyici mimarilerini anlama ve inşa etme yeteneğini göstermek için oluşturulmuştur.

**⚠️ Durum: Deneysel / Prototip**

Bu, eğitim ve deney amaçlı geliştirilen **başlangıç seviyesinde** bir dil uygulamasıdır. Şu anda temel aritmetik işlemleri, değişken tanımlamayı ve fonksiyon çağrılarını desteklemektedir. Prodüksiyon (canlı sistem) kullanımı için **uygun değildir**.

## 🛠 Özellikler

*   **Native Derleme**: LLVM aracılığıyla doğrudan makine koduna derlenir.
*   **Güçlü Tür Yapısı**: Temel tür çıkarımını içerir (şu anda `i64` destekler).
*   **Modern Sözdizimi**: Rust ve C'den esinlenilmiş, net blok yapıları ve anahtar kelime tabanlı tanımlamalar içerir.
*   **Yüksek Performans**: Güçlü LLVM altyapısı tarafından sağlanan backend optimizasyonu.

## 📦 Mimari

Derleyici Rust ile yazılmıştır ve derleme hattının her aşaması için modern kütüphaneler (crate) kullanır:

*   **Lexer**: `logos` (Yüksek performanslı tokenizasyon - sözcük analizi)
*   **Parser**: `chumsky` (Fonksiyonel kombinatör ayrıştırma)
*   **Hata Raporlama**: `ariadne` (Güzel, açıklamalı hata mesajları)
*   **Codegen**: `inkwell` (Güvenli LLVM bağlayıcıları - kod üretimi)

## 💻 Kurulum & Kullanım

### Gereksinimler
*   Rust (Cargo)
*   LLVM 14 (Bağlama/Linking işlemi için gereklidir)

### Derleyiciyi İnşa Etme (Build)
```bash
cd aura_compiler
cargo build --release
```

### Aura Kodunu Derleme
Oluşturulan binary dosyasını kullanarak `.aura` dosyalarını derleyebilirsiniz:

```bash
# 'app.aura' adında bir dosya oluşturun
fn main() {
    let x = 10;
    let y = 20;
    print(x * y);
}

# Derleyin ve Çalıştırın
cargo run --release -- app.aura
./app
```

## 🧠 Yapay Zeka Sorumluluk Reddi (Disclaimer)

Bu kod tabanı, bir yapay zeka programlama asistanının ham çıktısını içerir. Birçok alanda en iyi uygulamaları takip etse de, bazı tasarım kararları prototip aşamasında uygulama hızı ve basitliği önceliklendirecek şekilde verilmiştir. Kod yapısı ve mantığı, yapay zekanın otonom problem çözme yaklaşımını yansıtmaktadır.
