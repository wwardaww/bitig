<p align="center">
  <img src="./assets/logo.png" width="128" alt="Bitig — Türkçe (Bitig) IME" />
</p>

<h1 align="center">Bitig · Tarihî Türk Yazı Dilleri Yazım Motoru (IME)</h1>

<p align="center">
  <strong>Fiziksel klavyeni bozmadan sistem genelinde Çağatayca (`چ`) · Osmanlıca (`ع`) · Göktürkçe (`𐱅`) yaz.</strong><br/>
  <em>Open-source, 100% offline, layout-agnostic Turkic Input Method Engine (IME) written in Rust with native Linux/Pardus IBus, macOS InputMethodKit &amp; Windows TSF bridges.</em>
</p>

<p align="center">
  <a href="https://github.com/wwardaww/bitig/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wwardaww/bitig/ci.yml?style=for-the-badge&label=CI" alt="CI" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/Code-MPL--2.0-0e1e2e?style=for-the-badge" alt="Code License: MPL-2.0" /></a>
  <a href="./DATA-LICENSE.md"><img src="https://img.shields.io/badge/Lexicon%20Data-CC%20BY--NC--SA%204.0-ffc94d?style=for-the-badge" alt="Data License: CC BY-NC-SA 4.0" /></a>
  <img src="https://img.shields.io/badge/Entries-29%2C721%20Offline-00b4b6?style=for-the-badge" alt="29,721 Offline Entries" />
  <img src="https://img.shields.io/badge/FFI%20Latency-0.04%20ms-2f7a4b?style=for-the-badge" alt="0.04 ms FFI Latency" />
  <a href="https://github.com/sponsors/wwardaww"><img src="https://img.shields.io/badge/Sponsor-wwardaww-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="GitHub Sponsors — wwardaww" /></a>
</p>

<p align="center">
  <img src="./assets/live-demo.gif" width="820" alt="Ubuntu GNOME Metin Düzenleyici içinde Bitig Göktürkçe canlı yazım kaydı — atatürk çok yaşa" />
  <br/>
  <sub><em>Gerçek sistem kaydı (Ubuntu GNOME Metin Düzenleyici · IBus): alıştığınız Türkçe Q klavyesiyle <code>atatürk çok yaşa</code> → <code>𐱃𐱅𐰇𐰼𐰜⁚𐰲𐰸⁚𐰖𐱁𐰀</code></em></sub>
</p>

<p align="center">
  <img src="./assets/demo.gif" width="820" alt="Türkçe (Bitig) 3 yazı dili önizlemesi — Çağatayca, Osmanlıca ve Göktürkçe" />
  <br/>
  <sub><em>Üç tarihî yazı dili tek motorda: Çağatayca (<code>Shift+F7</code>), Osmanlıca (<code>Shift+F8</code>) ve Göktürkçe (<code>Shift+F9</code>)</em></sub>
</p>

---

**Bitig**, fiziksel klavye diziliminizi (**Türkçe Q**, **Türkçe F**, **Azerbaycan**, **İngilizce QWERTY** vb.) hiç bozmadan, işletim sistemindeki **her uygulamada** (tarayıcı, mesajlaşma, ofis, terminal, metin düzenleyici) modern Latin harfleriyle yazıp anında **Çağatayca (`چ`)**, **Osmanlıca (`ع`)** veya **Göktürkçe / Orhun tamgaları (`𐱅`)** ile metin üretmenizi sağlayan **%100 çevrimdışı**, açık kaynaklı ve çok platformlu bir **Yazım Motorudur (Input Method Engine — IME)**.

Sistem klavye ayarlarında yalın biçimde **`Türkçe (Bitig)`** / **`Turkish (Bitig)`** adıyla görünür; tuşlara bastıkça 29.721 maddelik gömülü sözlük ve ses/biçim kurallarıyla doğru tarihî imlâ adaylarını (`0,04 ms` içinde) doğrudan imlecinizin altında sunar.

<p align="center">
  <img src="./assets/gnome-settings.png" width="460" alt="Ubuntu / Pardus GNOME Klavye Giriş Kaynakları menüsünde Turkish (Bitig)" />
</p>

---

## Diğer Çözümlerden Farkı Ne? / Why Bitig?

Tarihî Türk yazı dilleriyle yazmak isteyen kullanıcılar genelde iki yoldan birine sıkışır: ya işletim sistemindeki statik klavye dizilimlerini (`Old Turkic`, `Ottoman Q/F`) ezberlemeye çalışır ya da her cümlede web sitelerinden kopyala-yapıştır yapar. **Bitig** bu ikisinin de sınırlarını aşan gerçek bir **akıllı yazım motorudur (IME)**:

| Özellik | Statik Klavye Dizilimleri (`Old Turkic`, `Ottoman Q/F`) | Web Siteleri & Kopyala-Yapıştır Araçları | **Bitig (`Türkçe (Bitig)` — Akıllı IME)** |
| :--- | :---: | :---: | :---: |
| **Fiziksel klavye alışkanlığını koruma (`Q`, `F`, `AZ`, `QWERTY`)** | Hayır (yeni tuş haritası ezberletir) | Kısmen (yalnızca tek sitede) | **Evet** — mevcut klavyenle olduğu gibi yaz |
| **Sistem geneli kullanım (WhatsApp, tarayıcı, ofis, terminal)** | Evet | Hayır (her mesajda kopyala-yapıştır) | **Evet** — doğrudan işletim sistemi seviyesinde |
| **Kalın/ince harf ve eşsesli ayrımı (`طاغ / داغ`, `سكا`, `𐰜 / 𐰚`)** | Hayır (kullanıcı her harfi elle seçer) | Sınırlı / kural tabanlı | **Evet** — 29.721 maddelik gömülü sözlük + aday listesi |
| **Türkçe ek çekimi & Orhun tamga uyumu (`-yor`, `-sak`, `ök/ük → 𐰜`)** | Hayır | Çoğu zaman eksik | **Evet** — Karluk, Oğuz ve Orhun biçim/imlâ motoru |
| **Göktürkçe otomatik `⁚` sözcük ayırıcısı & özel isim seçeneği** | Hayır | Nadiren | **Evet** (`Space → ⁚`, `Tab → saf`, `Orhun / Yeni` adayı) |
| **Tek araçla 3 tarihî Türk yazı dili (`چ · ع · 𐱅`)** | Hayır (her biri ayrı düzen) | Genelde tek alfabe | **Evet** — tek kısayolla (`Shift+F6–F9`) anında geçiş |
| **%100 çevrimdışı & sıfır gecikme (`0,04 ms`)** | Evet | Hayır (internet ve tarayıcı ister) | **Evet** — Rust yerel kütüphanesi, sıfır telemetri |

---

## Öne Çıkan Özellikler / Key Features

- **Klavye Diziliminden Tamamen Bağımsız (`<layout>default</layout>`):** Fiziksel klavyenizin tuş haritasına dokunmaz; Türkçe Q, Türkçe F, Azerbaycan (`ə, x, q`), klasik Türkoloji transkripsiyonu (`ñ, ḫ, ġ, ḳ, â`) ve düz ASCII (`gonul → gönül`, `yaxsi → yaxşı`, `turk → türk`, `tenri → teñri`, `dag → dağ`) girişlerinin tümünü destekler.
- **29.721 Maddelik Gömülü Sözlük (Sıfır İnternet, `0,04 ms` Sorgu):**
  - **Çağatayca (`چ`):** 10.489 madde + Karluk ses/biçim motoru (`yaxşı → 1 یاخشی · 2 یخشی · 3 یاخشیلیق`, `gönül → 1 كوڭول`, `onuda → 1 آنیدا`, `gerek → 1 كەرەك · 2 کیراک`, `unutma → 1 اونوتما`, `gibi → 1 کیبی · 2 ینکلیغ`).
  - **Osmanlıca (`ع`):** 17.542 madde + *Kāmûs-ı Türkî* eşsesli ayrımı (`dağ → 1 طاغ (dağ) · 2 داغ (yara/keder)`, `sana → 1 سكا · 2 سڭا`, `bana → 1 بكا · 2 بڭا`, `su → 1 صو`, `yoksa → 1 یوقسه`, `ama → 1 اما · 2 اعمی`) + Oğuz ek çekimi (`-yor → یور`, `-dır → در`, `-sak/-sek → ساق/سك`).
  - **Göktürkçe (`𐱅`):** 1.690 madde + tam Unicode `U+10C00–U+10C48` Orhun tamga motoru (`ök/ük/kö/kü` için daima `𐰜` `U+10C1C`, sıfır `U+10C30`; `türk → 𐱅𐰇𐰼𐰜`, `tanrı / tenri → 𐱅𐰭𐰼𐰃`, `android → 𐰦𐰺𐰆𐰃𐰓`, `gözükecek → 𐰏𐰇𐰔𐰜𐰲𐰚`, özel isimlerde `arda → 1 𐰺𐰑𐰀 (Orhun) · 2 𐰀𐰺𐰑𐰀 (Yeni)`).
  - **Akıllı Ayırıcı (`Space` vs `Tab / Enter`):** Göktürkçe modunda `Space` seçili adayı onaylayıp Orhun sözcük ayırıcısı **`⁚` (`U+205A`)** ekler; Çağatayca ve Osmanlıca'da standart boşluk bırakır. `Tab` veya `Enter` adayı ek ayırıcı olmadan saf hâliyle yazar.
  - **Latin (`Aa`):** Tek kısayolla (`Shift + F6`) anlık doğrudan yazım modu.
- **Tek Rust Çekirdek (`bitig-core`), Tüm İşletim Sistemleri:** `cdylib` + `staticlib` olarak derlenen çekirdek ortak [`core/include/bitig.h`](./core/include/bitig.h) C-ABI sözleşmesi üzerinden Linux IBus ve macOS `InputMethodKit` istemcilerine, Rust kütüphanesi olarak da doğrudan Windows TSF istemcisine hizmet verir; gelecekteki Android/iOS istemcileri de aynı çekirdeği kullanacaktır.

---

## Klavye Dizilimi Uyumluluğu / Keyboard Layout Compatibility

| Fiziksel Klavye | Uyumluluk | Örnek Giriş → Çıktı |
| :--- | :---: | :--- |
| **Türkçe Q** | **Tam** | `gönül → كوڭول` · `dağ → طاغ` · `türk → 𐱅𐰇𐰼𐰜` |
| **Türkçe F** | **Tam** | Tüm Türkçe Q/F harfleri doğrudan desteklenir |
| **Azerbaycan (`ə, x, q`)** | **Tam** | `yaxşı → یاخشی` · `gəldi → كەلدی` · `qara → قارا` |
| **İngilizce QWERTY (ASCII)** | **Tam** | `gonul → كوڭول` · `dag → طاغ` · `turk → 𐱅𐰇𐰼𐰜` · `tenri → 𐱅𐰭𐰼𐰃` |
| **Türkoloji Transkripsiyonu** | **Tam** | `köñül`, `ḫātūn`, `ḳut`, `ġazel`, `âlem` |

---

## Klavye Kısayolları (IBus, macOS & Windows)

| Kısayol | İşlev |
| :--- | :--- |
| `Shift + F6` | **Latin (`Aa`)** modu (doğrudan yazım) |
| `Shift + F7` | **Çağatayca (`چ`)** modu |
| `Shift + F8` | **Osmanlıca (`ع`)** modu |
| `Shift + F9` | **Göktürkçe (`𐱅`)** modu |
| `Ctrl + Shift + M` | Modlar arasında döngüsel geçiş |
| `↓` / `↑` | Adaylar arasında gezinme |
| `1`–`9` | Numaralı adayı tek tuşla seçme |
| `Space` | Seçili adayı onaylama + ayırıcı (**Göktürkçe'de `⁚`**, Çağatayca/Osmanlıca'da boşluk) |
| `Tab` / `Enter` | Seçili adayı ek boşluk/`⁚` olmadan saf hâliyle onaylama |
| `Esc` | Yazımı iptal etme |

---

## Kurulum / Installation

### Pardus 23/25 (GNOME & XFCE), Ubuntu 22.04+, Debian 12+

Hazır `.deb` paketini [GitHub Releases](https://github.com/wwardaww/bitig/releases/latest) sayfasından indirip tek komutla kurabilirsiniz:

```bash
curl -LO https://github.com/wwardaww/bitig/releases/latest/download/bitig_0.2.0_amd64.deb
sudo apt install ./bitig_0.2.0_amd64.deb
ibus restart
```

Veya kaynaktan üretip kurmak için:

```bash
git clone https://github.com/wwardaww/bitig.git
cd bitig
bash linux/packaging/build-deb.sh
sudo apt install ./dist/bitig_0.2.0_amd64.deb
ibus restart
```

Kurulumdan sonra:
1. **Ayarlar → Klavye → Giriş Kaynakları → `+` → Türkçe → `Türkçe (Bitig)`** kaynağını ekleyin.
2. `Super + Space` ile **Bitig**'e geçin; üst paneldeki **`چ` / `ع` / `𐱅` / `Aa`** simgesinden veya `Shift + F6–F9` ile yazım modunu seçin.

> **Not (Göktürkçe Yazı Tipi):** Ubuntu ve Pardus masaüstünde `fonts-noto-core` yüklüdür; sisteminizde tamgalar kutucuk görünüyorsa `sudo apt install fonts-noto-core` veya aşağıdaki açık lisanslı (`SIL OFL 1.1`) Göktürkçe fontlarından birini kurmanız yeterlidir.

### Fedora & Arch Linux (Kaynaktan Kurulum)

```bash
# Fedora bağımlılıkları:
sudo dnf install rust cargo ibus python3-gobject

# Arch Linux bağımlılıkları:
sudo pacman -S rust ibus python-gobject

# Derleme ve yerel kurulum
cargo build --release
bash linux/install-user.sh
```

### macOS (Apple Silicon `arm64` & Intel `x86_64`)

Hazır Universal (`arm64` + `x86_64`) `Bitig.app` paketini [GitHub Releases](https://github.com/wwardaww/bitig/releases/latest) sayfasından indirip kurun:

```bash
curl -LO https://github.com/wwardaww/bitig/releases/latest/download/Bitig-0.2.0-macos-universal.tar.gz
tar -xzf Bitig-0.2.0-macos-universal.tar.gz
mkdir -p "$HOME/Library/Input Methods"
cp -R Bitig.app "$HOME/Library/Input Methods/"
```

Veya kaynaktan derlemek için:

```bash
git clone https://github.com/wwardaww/bitig.git
cd bitig
bash macos/Bitig/build-macos.sh
cp -R dist/Bitig.app ~/Library/Input\ Methods/
```

Oturumu kapatıp açtıktan sonra **System Settings → Keyboard → Text Input → Edit → `+` → Turkish → `Bitig`** seçeneğini etkinleştirin.

### Windows 10 / 11 (`x64` & `x86`)

Hazır [GitHub Releases](https://github.com/wwardaww/bitig/releases/latest) paketini (`Bitig-0.2.0-windows.zip`) indirip çıkarın ve yönetici (**Administrator**) PowerShell'de kurulum betiğini çalıştırın:

```powershell
# Bitig-0.2.0-windows.zip arşivini çıkardığınız klasörde (Yönetici PowerShell):
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Kaynaktan derlemek için gereksinimler: [Rust](https://rustup.rs) (`stable-x86_64-pc-windows-msvc`) ve Visual Studio Build Tools (**C++ ile masaüstü geliştirme** iş yükü).

```powershell
git clone https://github.com/wwardaww/bitig.git
cd bitig
# 64-bit ve 32-bit TSF DLL'lerini derleyip dist\windows\ klasörüne hazırlar
powershell -ExecutionPolicy Bypass -File windows\build-windows.ps1
# Yönetici (Administrator) PowerShell'de:
powershell -ExecutionPolicy Bypass -File dist\windows\install.ps1
```

Kurulum, DLL'leri `C:\Program Files\Bitig` altına kopyalayıp `regsvr32` ile kaydeder ve **`Türkçe (Bitig)`** klavyesini Türkçe dil listenize ekler (**Ayarlar → Zaman ve dil → Dil ve bölge → Türkçe → Klavyeler**).

1. `Win + Space` ile **Türkçe (Bitig)** klavyesine geçin.
2. Görev çubuğundaki **`چ` / `ع` / `𐱅` / `Aa`** göstergesine sol tıklayarak modlar arasında dolaşın, sağ tıklayarak mod menüsünü açın ya da `Shift + F6–F9` kullanın. Seçtiğiniz mod tüm uygulamalarda hatırlanır.

Kaldırmak için yönetici PowerShell'de `powershell -ExecutionPolicy Bypass -File dist\windows\uninstall.ps1` komutunu çalıştırın.

> **Not (Göktürkçe Yazı Tipi):** Windows 10/11 ile gelen **Segoe UI Historic** Orhun tamgalarını destekler; aday penceresi Göktürkçe modda bu yazı tipini kullanır.

---

## Geliştirme ve Test / Development & Verification

```bash
# 1. Rust çekirdek birim, epigrafi ve FFI bellek güvenliği testleri
cargo test
cargo clippy --all-targets -- -D warnings

# 2. Release kütüphanesini derle ve Python IBus ctypes köprü testini çalıştır
cargo build --release
python3 linux/ibus/test_ibus_bridge.py

# 3. Pardus / Ubuntu / Debian .deb paketini üret ve doğrula
bash linux/packaging/build-deb.sh
dpkg-deb --info dist/bitig_0.2.0_amd64.deb
dpkg-deb --contents dist/bitig_0.2.0_amd64.deb
```

```powershell
# 4. Windows TSF köprüsü (windows/): test, clippy ve x64 + x86 DLL üretimi
cargo test -p bitig-windows
cargo clippy -p bitig-windows --all-targets -- -D warnings
powershell -ExecutionPolicy Bypass -File windows\build-windows.ps1
```

---

## Çok Platformlu Yol Haritası / Roadmap

| Platform | Mimari / Köprü | Durum |
| :--- | :--- | :---: |
| **Rust Çekirdek (`bitig-core`)** | 29.721 gömülü madde + C-ABI ([`core/include/bitig.h`](./core/include/bitig.h)) | **Hazır (`v0.2.0`)** |
| **Linux / Pardus / Ubuntu / Debian** | IBus (`Python GI` + `ctypes`) + `.deb` paketi | **Hazır (`v0.2.0`)** |
| **macOS (Universal `arm64 + x86_64`)** | Swift `InputMethodKit` (`Bitig.app`) + GitHub Releases | **Hazır (`v0.2.0`)** |
| **Windows 10 / 11 (`x64 + x86`)** | Rust Text Services Framework (TSF) COM DLL (`windows/`, `bitig_tsf.dll`) | **Hazır (`v0.2.0`)** |
| **Linux Wayland / KDE (Fcitx5)** | C++ Fcitx5 addon (`bitig.h` üzerinden) | Planlandı (`v0.3`) |
| **Android** | `InputMethodService` + Kotlin JNI (`libbitig_core.so`) | Planlandı (`v0.4`) |
| **iOS / iPadOS** | `UIInputViewController` + Swift `XCFramework` (`libbitig_core.a`) | Planlandı (`v0.4`) |

---

## Emeği Geçen Türkologlara ve Klasik Üstatlara Saygı / Scholarly Attribution

Bitig'in çevrimdışı gömülü sözlükleri, yüzyıllar boyunca Türk yazı dillerini yaşatan klasik sözlükçü ve edîplerin mirası ile açık lisanslı derlemler ve çağdaş Türkolojik araştırmalar üzerine inşa edilmiştir.

### Çağatay Türkçesi (`tr → chg`) — Çağdaş Türkologlar ve Birincil Kaynaklar (11 Eser)

| # | Yazar(lar) & Çevirmen | Tez Danışmanı | Eser Adı | Kurum / Dergi & Yıl | Erişim / DOI |
| :-: | :--- | :--- | :--- | :--- | :--- |
| 1 | **Dr. Farhad Rahimi** | Prof. Dr. Ahmet Bican Ercilasun | *Fethali Kaçar'ın Çağatay Türkçesi Sözlüğü (Lugat-ı Etrâkiyye)* | Gazi Üniversitesi SBE (Doktora Tezi), Haziran 2016 | [AVESİS](https://avesis.hacibayram.edu.tr/yonetilen-tez/ffbaa224-df34-4cbc-834f-81b61674538b/fethali-kacarin-cagatay-turkcesi-sozlugu) · [Google Scholar](https://scholar.google.com/citations?view_op=view_citation&hl=tr&user=eaQOK8kAAAAJ&citation_for_view=eaQOK8kAAAAJ:kVjdVfd2voEC) |
| 2 | **Abdul Khalil Ahmad Oughli** | Doç. Dr. Turgut Koçoğlu | *Bedayi‘ü’l-Lugat’ta Geçen Çağatay Türkçesi Kelimeler ve Örnek Beyitlerin İncelenmesi (Transkripsiyon-Çeviri)* | Erciyes Üniversitesi SBE (Yüksek Lisans Tezi), Temmuz 2020 | [Erciyes AVESİS](https://avesis.erciyes.edu.tr/file?id=cdf5136b-226c-442d-9b7e-3bff28027cef) |
| 3 | **Ayşenur Akgül** | Doç. Dr. Nursel Dinler | *Fethali Kaçar’ın Lugat-ı Etrâkiyye Adlı Çağatay Türkçesi Sözlüğü’ndeki Fiillerin Tematik Tasnifi* | Trakya Üniversitesi SBE (Yüksek Lisans Tezi), 2024 | [Trakya AVESİS](https://avesis.trakya.edu.tr/file?id=0bb58aed-bff4-4a8b-8059-dd9d0b0a1cde) |
| 4 | **Doç. Dr. Fatih Numan Küçükballı** (Selçuk Ü.) & **Doç. Dr. Muhsin Uygun** (Necmettin Erbakan Ü.) | — | *Ferheng-i Şu‘ûrî’de Yer Alan Çağatay Türkçesine Ait Söz Varlığı -İsimler-* | *Korkut Ata Türkiyat Araştırmaları Dergisi*, Sayı 15 (Nisan 2024), s. 640–672 | DOI: `10.51531/korkutataturkiyat.1441876` · [DergiPark](https://dergipark.org.tr/tr/download/article-file/3749487) |
| 5 | **Doç. Dr. Sevda Kaman** *(yayım tarihinde Dr. Öğr. Üyesi, Bartın Üniversitesi)* | — | *Şeyh Süleyman Efendi ve “Lugat-i Çağatay ve Türkî-i Osmânî”ye Tanık Olarak Katkıları* | *RumeliDE Dil ve Edebiyat Araştırmaları Dergisi*, Sayı 16 (Eylül 2019), s. 69–97 | DOI: `10.29000/rumelide.616886` · [Google Scholar](https://scholar.google.com/citations?view_op=view_citation&hl=tr&user=O1NDx9IAAAAJ&citation_for_view=O1NDx9IAAAAJ:YOwf2qJgpHMC) |
| 6 | **Nadim Gök** (Ankara Hacı Bayram Veli Ü.) | — | *Ferağî’nin Çağatay Türkçesi Sözlüğü* *(Dr. Farhad Rahimi'nin 2021 TDK neşri değerlendirmesi)* | *Gazi Türkiyat*, Güz 2021, Sayı 29, s. 269–279 | DOI: `10.34189/gtd.29.014` · [DergiPark](https://dergipark.org.tr/tr/download/article-file/2183162) |
| 7 | **Dr. Aynur Turgut** | Prof. Dr. M. Metin Karaörs | *Çağatay Türkçesinde Fiil* | Erciyes Üniversitesi SBE (Doktora Tezi), Nisan 2010 | [Erciyes AVESİS](https://avesis.erciyes.edu.tr/file?id=4b2dc1d7-8725-4e2d-b88c-e2f0544e4439) |
| 8 | **Dr. Filiz Meltem Erdem Uçar** | Prof. Dr. Çetin Pekacar | *Çağatay Türkçesinde İsim* | Erciyes Üniversitesi SBE (Doktora Tezi), Temmuz 2011 | [Erciyes AVESİS](https://avesis.erciyes.edu.tr/file?id=c6b76b2e-1fda-4973-89b6-659ff6fc7c9d) |
| 9 | **Prof. Dr. János Eckmann** · Çev. ve Yay. Haz.: **Prof. Dr. Mehmet Akalın** | — | *Çağatayca* (*Tarihî Türk Şiveleri* içinde, s. 211–245; özgün: *Das Tschagataische*, *PhTF* I, 1959) | Türk Kültürünü Araştırma Enstitüsü (TKAE) Yayınları, Ankara, 2. b., 1988 | TKAE Yayınları |
| 10 | **Dr. Öğr. Üyesi Sevim Erdem Yıldız** (Munzur Üniversitesi) | — | *Çağatay Türkçesinde /-GAy/ Gelecek Zaman Ekinin Sıfat-fiil Görevinde Kullanımı Üzerine* | *Korkut Ata Türkiyat Araştırmaları Dergisi*, Sayı 15 (Nisan 2024), s. 711–726 | DOI: `10.51531/korkutataturkiyat.1429236` · [DergiPark](https://dergipark.org.tr/tr/download/article-file/3697318) |
| 11 | **Prof. Dr. Nesrin Bayraktar** (Hacettepe Üniversitesi) | — | *Çağatay Türkçesinde Eski Uygur Türkçesi Temelli Özellikler* | *Türkbilig*, 2023/46, s. 277–283 | DOI: `turkbilig.1409720` · [DergiPark](https://dergipark.org.tr/tr/download/article-file/3619588) |

#### Klasik Çağatay Sözlükçülüğünün ve Edebiyatının Büyük Üstatları (6 Üstat)

- **Emîr Nizâmüddîn Ali Şîr Nevâî (1441–1501):** Klasik Çağatay Türkçesinin kurucu büyük şairi ve dil savunucusu (*Dört Dîvân*, *Hamse*, *Muhâkemetü'l-Lugateyn*, *Mahbûbü'l-Kulûb*, *Mecâlisü'n-Nefâyis*).
- **Tâli‘-i Îmânî Herevî (XV–XVI. yy.):** Sultan Hüseyin Baykara'nın buyruğuyla Nevâî'nin eserlerini açıklamak üzere *Bedâyi‘ü’l-Lugat*'ı kaleme alan Heratlı sözlükçü.
- **Muhammed bin Ziyâüddîn Hüseynî — Ferağî (XVI. yy.):** Halk dilinden ve Nevâî divanlarından derlediği özgün Çağatayca söz varlığını *Miftâhu'l-Lugat*'ta ölümsüzleştiren şair-sözlükçü.
- **Şu‘ûrî Hasan Efendi (ö. 1693):** Farsçadan Türkçeye hazırladığı dev *Ferheng-i Şu‘ûrî*'de çok sayıda Çağatayca kelimeyi kayıt altına alan Osmanlı sözlükçüsü.
- **Feth-Ali Kaçar-ı Kazvînî (XIX. yy.):** 1861'de İran'da Nevâî'nin külliyatı üzerine anıtsal *Lugat-ı Etrâkiyye* sözlüğünü telif eden Kaçar âlimi.
- **Hacı Şeyh Süleyman Efendi-i Özbekî el-Buhârî — Nakşî (1821–1890):** 1882'de İstanbul'da yayımladığı *Lugat-i Çağatay ve Türkî-i Osmânî* ile Tanzimat aydınlarına Çağatay Türkçesini tanıtan Buharalı âlim, diplomat ve şair.

### Osmanlı Türkçesi (`tr → ota`) Açık Lisanslı Sözlük ve Akademik Kaynakları

| Kaynak / Eser | Yazarlar / Kurum | Yıl | Doğrulanmış Lisans / Erişim |
| :--- | :--- | :---: | :--- |
| **Wiktionary & Türkçe Vikisözlük — Osmanlı Türkçesi (`ota`) Derlemi** *(Kaikki.org / Wiktextract)* | Wikimedia Katkıcıları · Tatu Ylonen (LREC 2022) | 2026 | `CC BY-SA 4.0` & `GFDL` · [Kaikki.org](https://kaikki.org/dictionary/Ottoman%20Turkish/index.html) |
| **Universal Dependencies — Ottoman Turkish BOUN Treebank** (`UD_Ottoman_Turkish-BOUN`) | Şaziye Betül Özateş, Tarık Emre Tıraş, Efe Eren Genç (Boğaziçi Ü.) & Esma Fatıma Bilgin Taşdemir (İstanbul Medeniyet Ü.) | 2024 | `CC BY-SA 4.0` · [GitHub](https://github.com/UniversalDependencies/UD_Ottoman_Turkish-BOUN) · [ACL](https://aclanthology.org/2024.law-1.18) |
| ***Kāmûs-ı Türkî*** *(1317/1901 özgün baskı — çekirdek imlâ doğrulama)* | Şemseddin Sâmi (Frashëri, 1850–1904) · İkdam Matbaası | 1901 | **Public Domain** · [Internet Archive](https://archive.org/details/Kmms-sTrk-emseddinSami) |
| ***A Turkish and English Lexicon*** *(1890 özgün baskı)* | Sir James William Redhouse (1811–1892) | 1890 | **Public Domain** · [Internet Archive](https://archive.org/details/redhouse-a-turkish-and-english-lexicon-shewing-in-english-the-significations-of-the-turkish-terms) |
| *Osmanlı Türkçesinde Kâf Harfi: Tasnif ve Seslendirme Meselesi* | Reyhan Keleş · *Cumhuriyet İlahiyat Dergisi* | 2021 | Açık Erişim · DOI: `10.18505/cuid.865033` |
| *Harekeli Bir Mi‘râciye’nin Dîbâcesi ve Osmanlı Türkçesinin İmlası* | Alper Günaydın · *TDK Türk Dünyası Dil ve Edebiyat Dergisi* | 2020 | Açık Erişim · DOI: `10.24155/tdk.2020.133` |
| *Osmanlı Türkçesi Metinlerinde Kapalı `/ė/` Sesi Üzerine* | Öznur Durgun · *RumeliDE Dil ve Edebiyat Araştırmaları Dergisi* | 2022 | Açık Erişim · DOI: `10.29000/rumelide.1221885` |

### Göktürkçe / Eski Türkçe (`tr → otk`) Açık Lisanslı Veri ve Epigrafik Kaynakları

| Kaynak / Eser | Yazarlar / Kurum | Yıl | Doğrulanmış Lisans / Erişim |
| :--- | :--- | :---: | :--- |
| **Orhun & Eski Türk Bengü Taşları Çekirdek Söz Varlığı** *(Köl Tigin 732, Bilge Kağan 735, Tonyukuk ~720, Irk Bitig)* | Köktürk Kağanlığı Epigrafik Mirası (Yollug Tigin, Bilge Tonyukuk) | VIII–IX. yy. | **Public Domain** · [Unicode U+10C00](https://www.unicode.org/charts/PDF/U10C00.pdf) |
| **Wiktionary & Türkçe Vikisözlük — Old Turkic (`otk`), Old Uyghur & Proto-Turkic** *(Kaikki.org)* | Wikimedia Katkıcıları · Tatu Ylonen (LREC 2022) | 2026 | `CC BY-SA 4.0` · [Kaikki.org](https://kaikki.org/dictionary/Old%20Turkic/index.html) |
| **Universal Dependencies for Old Turkish** (`UD_Old_Turkish-Clausal`) | Mehmet Oğuz Derin & Takahiro Harada (ACL UDW 2021) | 2021–2024 | `CC0 1.0 Universal` · [GitHub](https://github.com/UniversalDependencies/UD_Old_Turkish-Clausal) · [ACL](https://aclanthology.org/2021.udw-1.11) |
| **West Old Turkic Comparative Dataset (LoanwordBank CLDF)** | András Róna-Tas & Árpád Berta | 2011 / 2023 | `CC BY 4.0` · [GitHub](https://github.com/loanwordbank/ronataswestoldturkic) |
| **Temel Türkoloji Başvuru Eserleri** *(imlâ & dil bilgisi atıfları)* | Prof. Dr. Talât Tekin (*Orhon Türkçesi Grameri*, *Orhon Yazıtları*), Prof. Dr. Muharrem Ergin (*Orhun Abideleri*), Sir Gerard Clauson, Prof. Dr. Marcel Erdal, Prof. Dr. Ahmet Bican Ercilasun, Prof. Dr. Hatice Şirin, Prof. Dr. Cengiz Alyılmaz | 1968–2016 | Bilimsel Atıf *(tam metin/PDF dağıtılmaz)* |

### Önerilen Açık Lisanslı Göktürkçe (`U+10C00–U+10C48`) Yazı Tipleri

| Font Adı | Tasarımcı / Proje | Doğrulanmış Lisans | Kapsam | Kaynak Depo |
| :--- | :--- | :---: | :---: | :--- |
| **Noto Sans Old Turkic** *(v2.004)* | Google / The Noto Project Authors | **SIL OFL 1.1** | 73/73 + `⁚` (`U+205A`) | [notofonts/old-turkic](https://github.com/notofonts/old-turkic) |
| **Orkun** *(v1.000 — Regular & Bold)* | Emir Yasin Sarı & Erk Yurtsever | **SIL OFL 1.1** | 73/73 | [bitigchi/orkun](https://github.com/bitigchi/orkun) |
| **Kylych** *(v1.000)* | Emir Yasin Sarı | **SIL OFL 1.1** | 73/73 | [bitigchi/kylych](https://github.com/bitigchi/kylych) |

---

## İlgili Projeler / Related Projects

- **[`wwardaww/cagatay-translation`](https://github.com/wwardaww/cagatay-translation)** — %100 istemci taraflı Türkçe → Çağatayca, Osmanlıca ve Göktürkçe çeviri motoru, biçimbirim çözümleyici ve 14 çevrimdışı Türk lehçesi sesli okuma bileşeni.

---

## Lisans / Licensing

- **Yazılım Kodu (`core/`, `linux/`, `macos/`, `windows/`):** [Mozilla Public License 2.0 (`MPL-2.0`)](./LICENSE) — dosya bazlı copyleft; Debian, Pardus, Fedora, Arch resmî depoları ile macOS / iOS / Android mağazalarıyla tam uyumlu.
- **Gömülü Sözlük Verileri (`data/`):** [CC BY-NC-SA 4.0](./DATA-LICENSE.md) — tüm klasik üstatlar, açık veri derlemleri ve modern Türkoloji atıfları `DATA-LICENSE.md` dosyasında yer almaktadır.

---

## Destek Ol / Support

Tarihî Türk yazı dillerini tüm işletim sistemlerinde yaşatmak ve Android / iOS köprülerini hızlandırmak için projeye **GitHub Sponsors** üzerinden destek olabilirsiniz:

<p align="left">
  <a href="https://github.com/sponsors/wwardaww">
    <img src="https://img.shields.io/badge/GitHub%20Sponsors-wwardaww-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="GitHub Sponsors — wwardaww" />
  </a>
</p>
