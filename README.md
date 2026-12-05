# Text Inspector – Tauri 2

Majhna namizna aplikacija za predmet Platformno odvisen razvoj aplikacij (PORA, UM FERI, 2026/27). Vmesnik je statičen HTML, CSS in JavaScript, ki teče v sistemskem WebViewu. Analizo besedila izvede Rust prek Taurijevega IPC. Rust vrne število bajtov v UTF-8, število Unicode skalarnih vrednosti in vrstic ter podatke o nativnem procesu (OS, arhitektura in PID).

- [Zagon](#zagon)
- [Uporaba](#uporaba)
- [Kako deluje](#kako-deluje)
- [Kje je platformna odvisnost](#kje-je-platformna-odvisnost)
- [A. Tehnologija Tauri 2](#a-tehnologija-tauri-2)
- [B. Demonstracija](#b-demonstracija)
- [C. Uporaba v lastnem projektu ali vaji](#c-uporaba-v-lastnem-projektu-ali-vaji)
- [Kaj je bilo preverjeno](#kaj-je-bilo-preverjeno)
- [Viri](#viri)


## Zagon

### Predpogoji

| Kaj | Zakaj |
| --- | --- |
| Rust **1.92 ali novejši** (`rustup update stable`) | `tauri` 2.13.0 ima na crates.io `rust-version = 1.92`. Z Rustom 1.82 build ne uspe, ker odvisnost `time-core` zahteva edition 2024. |
| macOS: Xcode Command Line Tools (`xcode-select --install`) | prevajalnik in sistemski SDK |
| Windows: Microsoft C++ Build Tools in WebView2 | WebView2 je na Windows 10 (1803+) in 11 že nameščen |
| Linux: `libwebkit2gtk-4.1-dev` in ostali paketi iz [uradnih predpogojev](https://v2.tauri.app/start/prerequisites/) | WebKitGTK je WebView na Linuxu |

Node.js, npm in Tauri CLI za ta demo **niso potrebni**. Vmesnik nima build koraka, zato Rust vgradi mapo `ui/` neposredno (`build.frontendDist` v `tauri.conf.json`).

### Ukazi

```bash
git clone https://github.com/gorazdkotnik/PORA-Tauri-2.git
cd PORA-Tauri-2/src-tauri
cargo run
```

Prvi build prenese odvisnosti in traja nekaj minut, nadaljnji zagoni nekaj sekund. Odpre se okno **Text Inspector**. `cargo run` zaseda terminal, dokler je okno odprto, zato ostale ukaze poganjaj v drugem zavihku.

Vsi naslednji ukazi se izvajajo v mapi `src-tauri`.

Testi logike štetja:

```bash
cargo test
```

Release različica:

```bash
cargo build --release --features custom-protocol
./target/release/pora-tauri-demo
```

`cargo build` naredi samo izvršljiv program, namestitvenega paketa (`.dmg`, `.msi`, `.deb`) ne. Te ustvari Tauri CLI z ukazom `tauri build`, ki ga ta demo ne uporablja. Nastavitev `bundle.active: false` v `tauri.conf.json` vpliva samo na Tauri CLI. Feature `custom-protocol` je tisti, ki ga Tauri CLI vklopi pri produkcijskem buildu.

## Uporaba

### Običajni potek

1. V polju **Vhodno besedilo** je že primer `A🙂č` in v drugi vrstici `Rust`.
2. Klikni **Analiziraj v Rustu**.
3. Desno se izpiše:

   | Polje | Vrednost | Zakaj |
   | --- | --- | --- |
   | Bajti v UTF-8 | 12 | A = 1, 🙂 = 4, č = 2, `\n` = 1, Rust = 4 |
   | Unicode skalarne vrednosti | 8 | A, 🙂, č, `\n`, R, u, s, t |
   | Vrstice | 2 | |

   Pod tem je npr. `macos / aarch64 · PID 16067`, spodaj pa "Analiza zaključena."

Za primerjavo: JavaScriptov `"A🙂č\nRust".length` vrne 9, ker šteje enote UTF-16 in je emoji v UTF-16 sestavljen iz dveh enot. To je druga enota, ne manj natančno štetje: `[...s].length` v JavaScriptu prav tako vrne 8.

### Napaka: vnos je prevelik

Rust zavrne vnos, daljši od 16 KiB (16 384 bajtov) v UTF-8 (`MAX_INPUT_BYTES` v [`src-tauri/src/text.rs`](src-tauri/src/text.rs)). Meja je v bajtih in ne v številu skalarnih vrednosti.

1. Na macOS v drugem zavihku terminala pripravi vnos s 4097 emojiji (4097 skalarnih vrednosti, 16 388 bajtov):
   ```bash
   python3 -c "print('🙂' * 4097, end='')" | pbcopy
   ```
   Na drugih sistemih lahko prilepiš katerokoli besedilo, daljše od 16 384 bajtov.
2. V aplikaciji klikni v polje, izberi vse in prilepi.
3. Klikni **Analiziraj v Rustu**.
4. Vse tri vrednosti se vrnejo na **—**, opis procesa na "Nativni proces se prikaže po analizi.", spodaj pa se rdeče izpiše **"Vnos presega 16 KiB v UTF-8."**

Ta besedila prihajajo iz bloka `catch` v [`ui/main.js`](ui/main.js) (vrstice 33–37), sporočilo napake pa iz Rusta.

### Odpiranje brez Taurija

Če vmesnik odpreš v navadnem brskalniku, `window.__TAURI__` ne obstaja. Gumb je onemogočen, izpiše se "Za izvedbo analize odpri aplikacijo iz Tauri." ([`ui/main.js`](ui/main.js), vrstice 10–15). Mapo je treba streči prek HTTP, ker brskalnik `<script type="module">` iz `file://` ne naloži:

```bash
python3 -m http.server 8000 -d ui    # v korenu repozitorija, nato odpri http://localhost:8000
```

Preverjeno v Chromu (headless): prek HTTP je gumb onemogočen in sporočilo izpisano, pri odpiranju `index.html` neposredno iz `file://` pa se `main.js` ne izvede.

### Zaslonski posnetki


Običajni potek:

![Text Inspector po uspešni analizi](docs/images/text-inspector-ok.png)

Napaka pri prevelikem vnosu:

![Text Inspector z napako pri prevelikem vnosu](docs/images/text-inspector-error.png)

Demo ne potrebuje dodatne strojne opreme.

## Kako deluje

```mermaid
sequenceDiagram
    participant UI as WebView (ui/main.js)
    participant Core as Tauri Core (Rust)
    participant Cmd as inspect_text (main.rs)
    participant Text as text::inspect (text.rs)
    UI->>Core: invoke("inspect_text", { text: text.value })
    Core->>Core: razčleni telo zahteve (JSON, celoten niz)
    Core->>Core: preveri capability main / allow-inspect-text
    Core->>Cmd: pretvorba argumenta text v &str
    Cmd->>Text: inspect(text)
    Text-->>Cmd: Ok(TextStats) ali Err("Vnos presega 16 KiB v UTF-8.")
    Cmd-->>Core: Inspection { bytes, scalarValues, lines, os, architecture, processId }
    Core-->>UI: Promise se razreši (JSON) ali zavrne z napako
```

| Datoteka | Vloga |
| --- | --- |
| [`ui/index.html`](ui/index.html), [`ui/style.css`](ui/style.css) | vmesnik |
| [`ui/main.js`](ui/main.js) | pokliče `window.__TAURI__.core.invoke` in prikaže rezultat ali napako |
| [`src-tauri/src/main.rs`](src-tauri/src/main.rs) | ukaz `inspect_text`, registracija v `tauri::Builder` |
| [`src-tauri/src/text.rs`](src-tauri/src/text.rs) | štetje in meja 16 KiB, trije testi |
| [`src-tauri/build.rs`](src-tauri/build.rs) | `AppManifest::commands(&["inspect_text"])` ustvari dovoljenje `allow-inspect-text` |
| [`src-tauri/capabilities/main.json`](src-tauri/capabilities/main.json) | dovoli ukaz samo oknu `main` |
| [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) | okno, `withGlobalTauri`, CSP, pot do `ui/` |

## Kje je platformna odvisnost

| Mesto | Kaj je odvisno od platforme |
| --- | --- |
| WebView | Isti `ui/` izriše WKWebView na macOS, WebView2 (Chromium) na Windows in WebKitGTK na Linuxu. WebView ni del aplikacije: release build na macOS je dinamično povezan na `/System/Library/Frameworks/WebKit.framework` (preverjeno z `otool -L`). |
| `inspect_text` v [`main.rs`](src-tauri/src/main.rs) (vrstice 26–28) | `std::env::consts::OS` in `ARCH` sta konstanti, ki ju določi prevajalnik za ciljno platformo. Ista koda vrne `macos / aarch64` na Macu z Apple Silicon in npr. `windows / x86_64` na Windows. `std::process::id()` pa ni konstanta: PID dodeli operacijski sistem ob zagonu. |
| [`main.rs`](src-tauri/src/main.rs), vrstica 1 | `windows_subsystem = "windows"` vpliva samo na release build za Windows (brez konzolnega okna). |
| CSP v [`tauri.conf.json`](src-tauri/tauri.conf.json) | `connect-src` dovoli `ipc:` in `http://ipc.localhost`, ker Tauri IPC na Windows (in Androidu) teče prek `http://ipc.localhost`, drugod prek protokola `ipc:`. |
| Ikone | `icon.png` in `icon.ico` (Windows) v `src-tauri/icons/` |
| Build | Program je treba prevesti za vsak sistem posebej. Za macOS potrebuješ Mac. |

## A. Tehnologija Tauri 2

Podatki v tem razdelku so bili preverjeni **5. 12. 2026**, razen kjer je navedeno drugače.

### Zakaj Tauri 2 in povezava s platformno odvisnim razvojem

Tauri je ogrodje za aplikacije, kjer je vmesnik spletni, zaledje pa v Rustu. Za razliko od Electrona ne zapakira svojega brskalnika, ampak uporabi WebView, ki ga ima operacijski sistem. Uradna dokumentacija to opiše tako, da so knjižnice WebView "not included in your final executable but dynamically linked at runtime" ([Process Model][process-model]). Od različice 2.0 (izšla 2. 10. 2024) podpira tudi Android in iOS ([Tauri 2.0][blog-20]).

Zato je tema dobra za PORA: koda vmesnika je skupna, izvaja pa jo različen pogon na vsaki platformi, Rust pa se prevede za vsak ciljni sistem posebej. V tem projektu se to vidi na treh mestih:

1. `inspect_text` v [`src-tauri/src/main.rs`](src-tauri/src/main.rs) vrne `std::env::consts::OS` in `ARCH`, ki ju določi prevajalnik za ciljno platformo.
2. Release build na macOS je povezan na sistemski `WebKit.framework` (`otool -L`), torej WebView ni del mojega programa.
3. CSP v [`tauri.conf.json`](src-tauri/tauri.conf.json) mora dovoliti dva različna naslova za IPC, ker Tauri na Windows in Androidu uporablja `http://<shema>.localhost`, na macOS, iOS in Linuxu pa `<shema>://localhost` ([dokumentacija `register_uri_scheme_protocol`][docs-uri-scheme]).

Podrobnejša tabela je v razdelku [Kje je platformna odvisnost](#kje-je-platformna-odvisnost).

### Prednosti in slabosti

**Prednosti**

- **Majhen program.** Tauri navaja, da je minimalna aplikacija lahko manjša od 600 KB ([What is Tauri?][start]). Moj release build na macOS ima 10,3 MB (10 336 544 B), po `strip` 6,8 MB (6 801 000 B), brez dodatnih nastavitev v `Cargo.toml`, merjeno 5. 12. 2026. Za manjšo velikost Tauri priporoča nastavitve profila release, kot sta `lto` in `opt-level = "s"` ([App Size][size]). Za primerjavo Microsoft navaja, da ima samostojna (Fixed Version) različica WebView2 več kot 250 MB ([WebView2 distribution][webview2-dist]), Tauri pa uporabi skupni sistemski runtime.
- **Jasna varnostna meja.** Koda v WebViewu dostopa do sistema samo prek IPC, capabilities pa določijo, kateri ukazi so dovoljeni kateremu oknu ([Security][security], [Capabilities][capabilities]). V tem projektu `capabilities/main.json` dovoli `inspect_text` samo oknu `main`.
- **Rust v zaledju.** Napake se vrnejo kot `Result`, kar se v JavaScriptu preslika v zavrnjen `Promise` ([Calling Rust][calling-rust]). Tako je obravnava napake v demu napisana.
- **En vmesnik za pet platform** (Windows, macOS, Linux, Android, iOS) in uradni vtičniki za datoteke, obvestila, sistemsko vrstico in drugo ([Tauri 2.0][blog-20], [Plugins][plugins]).

**Slabosti**

- **Različni WebViewi.** Windows uporablja WebView2 (Chromium), macOS in iOS WKWebView, Linux WebKitGTK, Android sistemski WebView. Na macOS se WebKit posodablja samo s sistemom, na Linuxu se različice WebKitGTK med distribucijami močno razlikujejo ([Webview Versions][webview-versions]). Isti CSS ali JavaScript je zato treba preizkusiti na vsaki platformi.
- **Gradnja je vezana na platformo.** Za macOS in iOS je potreben Mac ([App Store][app-store], [Prerequisites][prerequisites]), `.msi` za Windows se da narediti samo na Windows ([Windows Installer][windows-installer]), Linux paket pa je treba zgraditi na najstarejšem sistemu, ki ga želiš podpirati ([Debian][debian]).
- **Rust orodja.** Prvi build traja nekaj minut ([Develop][develop]). Najnižja različica Rusta se je pri `tauri` dvignila z 1.77.2 (do 2.11.6) na 1.90 (2.12.0) in 1.92 (2.13.0) ([crates.io][crates-tauri-version]). To sem občutil sam: z Rustom 1.82 projekt ni šel skozi build.
- **Mobilna podpora je mlajša.** Ob izidu 2.0 je ekipa zapisala, da z razvojno izkušnjo na mobilnih napravah še ni zadovoljna in da vsi uradni vtičniki ne podpirajo mobilnih platform ([Tauri 2.0][blog-20]).

### Licenca

| | Licenca | Vir |
| --- | --- | --- |
| Tauri (tehnologija) | **MIT ali Apache-2.0** (dvojna licenca, uporabnik izbere eno). Datoteki `LICENSE-MIT` in `LICENSE-APACHE-2.0` v repozitoriju, enako na crates.io in npm. Logotip je pod ločeno licenco CC-BY-NC-ND. | [Cargo.toml][tauri-cargo], [LICENSE.spdx][tauri-spdx], [README][tauri-readme] |
| Ta repozitorij | Trenutno **brez datoteke LICENSE**, kar pomeni, da so vse pravice pridržane. Licenco izberem sam pred objavo. | |

GitHub v polju `license` svojega API-ja za `tauri-apps/tauri` prikaže samo `Apache-2.0`, ker izbere eno od zaznanih licenc. Prava licenca je dvojna.

### Vzdrževanje in skupnost

Projekt vodi The Tauri Programme within the Commons Conservancy prek delovne skupine in odbora ([Governance][governance]). Podjetje CrabNebula je od leta 2023 partner projekta in za razvoj in vzdrževanje Taurija namenja redno zaposlene inženirje ([CrabNebula partnership][crabnebula]). Donacije zbirajo na Open Collective.

| Podatek | Vrednost (5. 12. 2026) | Kaj številka meri |
| --- | --- | --- |
| Zadnji commit na privzeti veji `dev` | 5. 12. 2026, 01:42 UTC ([`f581294`][gh-commit], PR #16728) | datum commita na `dev`, ne izdaje |
| Zadnja izdaja | `tauri` 2.13.0, 28. 11. 2026 | objava izdaje na GitHubu in crates.io |
| Commiti v zadnjih 13 tednih | 371 | vsota zadnjih 13 tednov v polju `all` [statistike participation][gh-participation] za privzeto vejo |
| Prispevkarji | 447 računov GitHub, 650 skupaj z anonimnimi | avtorji commitov na privzeti veji. GitHub z računi poveže samo prvih 500 e-poštnih naslovov avtorjev, ostale prikaže kot anonimne, zato je 447 spodnja meja, 650 pa lahko isto osebo šteje večkrat. To niso aktivni razvijalci. |
| Zvezdice | 113 580 | uporabniki GitHuba, ki so repozitorij označili, ne uporabniki Taurija |
| Forki | 4269 | kopije repozitorija, pogosto samo za pull request |
| Odprte zadeve | 1484 | odprti issueji **in** pull requesti skupaj |

Viri: [GitHub API repozitorija][gh-api-repo], [contributors][gh-api-contributors], [izdaja 2.13.0][gh-release], [dokumentacija GitHub o anonimnih prispevkarjih][gh-docs-contributors].

### Razširjenost

Javnega podatka o številu uporabnikov ali aplikacij nisem našel. Zadnja uradna anketa skupnosti (za leto 2022, objavljena februarja 2023) je imela nekaj več kot 600 odgovorov in števila uporabnikov ne navaja ([Community survey][survey]). Spodaj so zato **približki**, ki merijo prenose ali odvisnosti, ne ljudi:

| Približek | Vrednost | Obdobje | Opomba |
| --- | --- | --- | --- |
| Prenosi crate `tauri` | 51 301 838 | od 2019 do 5. 12. 2026 | vse različice, vključno s CI, zrcali in boti ([crates.io][crates-tauri]) |
| Prenosi crate `tauri` | 21 980 423 | zadnjih 90 dni | isto ([crates.io][crates-tauri]) |
| Prenosi `@tauri-apps/api` | 5 555 170 | 28. 11.–4. 12. 2026 | npm šteje prenose paketov, ne ljudi ([npm API][npm-api], [npm o številkah][npm-counts]) |
| Prenosi `@tauri-apps/cli` | 5 109 707 | 28. 11.–4. 12. 2026 | isto ([npm API][npm-cli]) |
| Javni repozitoriji GitHub, odvisni od crate `tauri` | 73 774 | stanje 5. 12. 2026 | GitHub dependency graph, približna številka, vključuje forke in poskusne projekte ([dependents][gh-dependents]) |
| Crati na crates.io, odvisni od `tauri` | 849 | stanje 5. 12. 2026 | večinoma vtičniki in knjižnice, aplikacij se običajno ne objavlja na crates.io ([crates.io][crates-revdeps]) |

Številk iz različnih vrstic ne gre seštevati, ker se prekrivajo. Ta demo ne uporablja npm paketov, zato npm številke opisujejo širši ekosistem.

### Časovna in prostorska zahtevnost

Operacija je en klic `inspect_text`. Vhod **n** je dolžina besedila v bajtih UTF-8 (`text.len()`), zgornja meja je 16 384.

| Del izvedbe | Čas | Dodatni prostor | Zakaj |
| --- | --- | --- | --- |
| `text::inspect` v Rustu | O(n) | O(1) | `len()` je O(1), `chars().count()` in `lines().count()` vsak enkrat preletita niz. Iteratorja ne alocirata. |
| Sestava odgovora `Inspection` | O(1) | O(1) | štiri števila in dva kratka niza, neodvisno od n |
| Prenos argumenta prek IPC (JS → JSON → Rust) | O(n) | O(n) | celoten niz se serializira v JSON, Tauri telo zahteve razčleni še pred preverjanjem capability, nato se argument pretvori v `&str` |
| Celoten klic | O(n) | O(n) | prevlada prenos argumenta |

Pomembna posledica: meja 16 KiB omeji samo obdelavo v Rustu. Niz se prenese čez IPC in razčleni, preden ga Rust zavrne, zato meja ne zmanjša stroška prenosa velikega vnosa. Enako velja za zavrnitev zaradi capability.

**Meritev (samo Rust del).** Isto štetje kot v `text::inspect`, brez meje, release build, Apple M2 Pro, macOS 27.0.1, rustc 1.100.1, 5. 12. 2026. Za vsako velikost je niz ponovitev `"A🙂č\nRust "`, izmerjen z `std::time::Instant` kot povprečje `max(50 000 000 / n, 20)` klicev po 10 % ogrevanja. Koda meritve ni del aplikacije:

<details>
<summary>Koda meritve (ločen projekt, <code>cargo run --release</code>)</summary>

```rust
use std::hint::black_box;
use std::time::Instant;

fn count(t: &str) -> (usize, usize, usize) {
    (t.len(), t.chars().count(), t.lines().count())
}

fn main() {
    let unit = "A🙂č\nRust "; // 13 bajtov
    for target in [1024usize, 4096, 16384, 65536, 262144, 1048576] {
        let s = unit.repeat(target / unit.len());
        let iters = (50_000_000 / s.len()).max(20);
        for _ in 0..iters / 10 { black_box(count(black_box(&s))); }
        let t0 = Instant::now();
        for _ in 0..iters { black_box(count(black_box(&s))); }
        let ns = t0.elapsed().as_nanos() as f64 / iters as f64;
        println!("n={} B {:.0} ns/klic {:.3} ns/B", s.len(), ns, ns / s.len() as f64);
    }
}
```

</details>


| n (bajti) | čas na klic | čas na bajt |
| ---: | ---: | ---: |
| 1 014 | 0,75 µs | 0,74 ns |
| 4 095 | 2,3 µs | 0,56 ns |
| 16 380 | 9,2 µs | 0,56 ns |
| 65 533 | 37 µs | 0,57 ns |
| 262 132 | 148 µs | 0,57 ns |
| 1 048 567 | 595 µs | 0,57 ns |

Čas na bajt je konstanten, kar potrjuje linearno rast. Časa IPC prenosa in izrisa v WebViewu nisem meril.

### Scenariji uporabe

Primeri aplikacij so iz seznama skupnosti awesome-tauri pred odstranitvijo razdelka z aplikacijami ([stanje pred 20. 8. 2026][awesome]) in s strani uradnih vtičnikov ([Plugins][plugins]).

1. **Lokalna orodja za datoteke in medije**, kjer podatki ne zapustijo računalnika (npr. Spacedrive, Basset).
2. **Pripomočki v sistemski vrstici** (tray), npr. KFtray za posredovanje vrat v Kubernetesu.
3. **Interna orodja v podjetju**, npr. odjemalca JumpServer in Defguard (VPN). Ukazi so omejeni s capabilities, posodobitve prek vtičnika Updater.
4. **Urejevalniki zapiskov brez povezave**, npr. Inkwell, s shranjevanjem prek vtičnikov Store ali SQL.
5. **Odjemalci za strojno opremo**: serijska vrata, BLE ali tiskalniki računov prek vtičnikov skupnosti (`tauri-plugin-serialplugin`, `tauri-plugin-esc-pos`).
6. **Razvijalska orodja**, npr. DevTools-X ali SQL odjemalec Seaquel.
7. **Upravitelji gesel in varnostna orodja**, npr. OneKeePass, z uradnim vtičnikom Stronghold za šifrirano shrambo.
8. **Aplikacije za več naprav** z isto kodo na namizju in telefonu, npr. Flying Carpet za prenos datotek med Androidom, iOS in računalnikom.

### Ustreznost teme

> **Odprto, potrdim pred oddajo:** da sta za temo Tauri 2 v profesorjevi razpredelnici največ dva študenta in da Tauri 2 pri študiju še ni bil obravnavan. Prosojnici L06 (Objavi/Naroči in Senzorji) Taurija ne omenjata, celotnega gradiva pa še nisem pregledal. Ko je potrjeno, ta odstavek zamenjam s potrditvijo.

## B. Demonstracija

- Repozitorij: <https://github.com/gorazdkotnik/PORA-Tauri-2>.

  > **Odprto, pred oddajo:** na dan 5. 12. 2026 je repozitorij na GitHubu **zaseben in prazen**, zato `git clone` iz razdelka Zagon še ne deluje. Po commitu in pushu ga naredim javnega (Settings, Danger Zone, Change visibility) in ta opomba se odstrani.
- Predpogoji, ukazi in uporaba: [Zagon](#zagon) in [Uporaba](#uporaba).
- Izjema: [Napaka: vnos je prevelik](#napaka-vnos-je-prevelik). Obravnava obstaja na obeh straneh: Rust vrne `Err`, JavaScript ga ujame v `catch` in prikaže.
- Strojna oprema: ni potrebna.

## C. Uporaba v lastnem projektu ali vaji

Tauri 2 zaenkrat uporabljam **samo v tem demonstracijskem repozitoriju**. V drugem lastnem projektu ali vaji ga še nisem uporabil, zato ta kriterij še ni izpolnjen.

Najmanjša smiselna vključitev bi bila ena od teh možnosti. Katera šteje, potrdim s profesorjem:

- **Spremljevalno namizno orodje za projekt TriFlow** (PORA, Android). V 2. sklopu bo TriFlow lokacije shranjeval trajno, npr. v JSON. Tauri aplikacija bi z enim Rust ukazom, zaščitenim s capability, prebrala izvoženo datoteko in lokacije prikazala na namizju. Vzorec bi bil enak kot `inspect_text`.
- **Tauri vmesnik za vajo pri drugem predmetu**, ki že ima Rust ali spletni del, kjer Tauri zamenja ročni zagon iz terminala.

Ko bo vključitev narejena, tu navedem repozitorij, datoteke in mesto, kjer se to vidi.

## Kaj je bilo preverjeno

Okolje: macOS 27.0.1, Apple M2 Pro (arm64), rustc 1.100.1, `tauri` 2.13.0, `tauri-build` 2.8.0, `wry` 0.58.2, `tao` 0.38.0. Datum: 5. 12. 2026.

| Preverjanje | Rezultat |
| --- | --- |
| `cargo build` z Rustom 1.82 | ne uspe: `feature 'edition2024' is required` (odvisnost `time-core`) |
| `cargo build` z Rustom 1.100.1 | uspe |
| `cargo test` | 3 testi uspejo |
| `cargo run` | odpre se okno velikosti 910 × 640, proces `pora-tauri-demo` |
| `ui/` v headless Chromu | prek HTTP: gumb onemogočen, sporočilo "Za izvedbo analize odpri aplikacijo iz Tauri."; prek `file://` se `main.js` ne izvede |
| Zunanje povezave v README | vse vrnejo HTTP 200 (crates.io samo z brskalniškimi glavami) |
| `cargo build --release --features custom-protocol` | 10,3 MB (9,9 MiB), `otool -L` pokaže `/System/Library/Frameworks/WebKit.framework` |
| IPC s Taurijevim testnim runtimeom (`tauri::test`, začasen test, ni v repozitoriju) | okno `main`, vnos `A🙂č\nRust`: `bytes 12, scalarValues 8, lines 2, os "macos", architecture "aarch64"`. Vnos s 4097 emojiji (16 388 B): `Err("Vnos presega 16 KiB v UTF-8.")`. Okno `other`: `inspect_text not allowed on window "other" ... allowed on: [windows: "main", URL: local]`. Capability brez `allow-inspect-text`: `inspect_text not allowed. Permissions associated with this command: allow-inspect-text`. Obe sporočili sta iz debug builda, release build vrne krajše `Command inspect_text not allowed by ACL`. |

Klikanje v vmesniku in izpis v WebViewu nista bila avtomatsko preverjena. Pričakovani izpis v razdelku [Uporaba](#uporaba) izhaja iz kode v `ui/main.js` in iz zgornjega odgovora IPC. Na Windows in Linuxu aplikacija ni bila preizkušena.

## Viri

Vsi viri so bili odprti 5. 12. 2026.

Uradna dokumentacija Tauri 2:

- [Process Model][process-model], [Architecture][architecture], [Inter-Process Communication][ipc], [Calling Rust from the Frontend][calling-rust]
- [Security][security], [Capabilities][capabilities], [Webview Versions][webview-versions]
- [Prerequisites][prerequisites], [Develop][develop], [What is Tauri?][start], [Plugins][plugins]
- [App Store][app-store], [Windows Installer][windows-installer], [Debian][debian]
- [Tauri 2.0 Stable Release][blog-20], [Governance][governance], [CrabNebula partnership][crabnebula], [Community survey 2022][survey]
- [`Builder::register_uri_scheme_protocol` na docs.rs][docs-uri-scheme], [App Size][size]

Repozitorij in registri:

- [tauri-apps/tauri][gh-repo], [Cargo.toml][tauri-cargo], [LICENSE.spdx][tauri-spdx], [README][tauri-readme], [izdaja tauri-v2.13.0][gh-release]
- [GitHub API: repozitorij][gh-api-repo], [commit f581294][gh-commit], [GitHub API: participation][gh-participation], [GitHub API: contributors][gh-api-contributors], [GitHub docs: contributors][gh-docs-contributors], [GitHub dependents (crate tauri)][gh-dependents]
- [crates.io: tauri][crates-tauri], [crates.io: tauri 2.13.0][crates-tauri-version], [crates.io: reverse dependencies][crates-revdeps]
- [npm API: @tauri-apps/api][npm-api], [npm API: @tauri-apps/cli][npm-cli], [npm: kako štejejo prenose][npm-counts]
- [Microsoft: WebView2 distribution][webview2-dist]
- [awesome-tauri pred odstranitvijo aplikacij][awesome]

[process-model]: https://v2.tauri.app/concept/process-model/
[architecture]: https://v2.tauri.app/concept/architecture/
[ipc]: https://v2.tauri.app/concept/inter-process-communication/
[calling-rust]: https://v2.tauri.app/develop/calling-rust/
[security]: https://v2.tauri.app/security/
[capabilities]: https://v2.tauri.app/security/capabilities/
[webview-versions]: https://v2.tauri.app/reference/webview-versions/
[prerequisites]: https://v2.tauri.app/start/prerequisites/
[develop]: https://v2.tauri.app/develop/
[start]: https://v2.tauri.app/start/
[plugins]: https://v2.tauri.app/plugin/
[app-store]: https://v2.tauri.app/distribute/app-store/
[windows-installer]: https://v2.tauri.app/distribute/windows-installer/
[debian]: https://v2.tauri.app/distribute/debian/
[blog-20]: https://v2.tauri.app/blog/tauri-20/
[governance]: https://v2.tauri.app/about/governance/
[crabnebula]: https://v2.tauri.app/blog/partnership-crabnebula/
[survey]: https://v2.tauri.app/blog/tauri-community-growth-and-feedback/
[docs-uri-scheme]: https://docs.rs/tauri/2.13.0/tauri/struct.Builder.html#method.register_uri_scheme_protocol
[gh-repo]: https://github.com/tauri-apps/tauri
[gh-commit]: https://github.com/tauri-apps/tauri/commit/f581294f53742d42fdea7553d5b93054d6bd7c03
[gh-participation]: https://api.github.com/repos/tauri-apps/tauri/stats/participation
[size]: https://v2.tauri.app/concept/size/
[tauri-cargo]: https://github.com/tauri-apps/tauri/blob/dev/Cargo.toml
[tauri-spdx]: https://github.com/tauri-apps/tauri/blob/dev/LICENSE.spdx
[tauri-readme]: https://github.com/tauri-apps/tauri/blob/dev/README.md#licenses
[gh-release]: https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.0
[gh-api-repo]: https://api.github.com/repos/tauri-apps/tauri
[gh-api-contributors]: https://api.github.com/repos/tauri-apps/tauri/contributors?per_page=1&anon=1
[gh-docs-contributors]: https://docs.github.com/en/rest/repos/repos#list-repository-contributors
[gh-dependents]: https://github.com/tauri-apps/tauri/network/dependents?package_id=UGFja2FnZS0zMjE5NzQ3NzM0
[crates-tauri]: https://crates.io/crates/tauri
[crates-tauri-version]: https://crates.io/crates/tauri/2.13.0
[crates-revdeps]: https://crates.io/crates/tauri/reverse_dependencies
[npm-api]: https://api.npmjs.org/downloads/point/last-week/@tauri-apps/api
[npm-cli]: https://api.npmjs.org/downloads/point/last-week/@tauri-apps/cli
[npm-counts]: https://blog.npmjs.org/post/92574016600/numeric-precision-matters-how-npm-download-counts-work.html
[webview2-dist]: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution
[awesome]: https://github.com/tauri-apps/awesome-tauri/blob/c625de266743519d82105ff42ea46528769ec3df/README.md
