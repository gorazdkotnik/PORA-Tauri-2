# Text Inspector (Tauri 2)

Mini projekt za predmet Platformno odvisen razvoj aplikacij (PORA, FERI, 2026/27). Tema je Tauri 2 in kako namizna aplikacija s spletnim vmesnikom dostopa do nativne kode.

Aplikacija je preprosta: v okno vpišeš besedilo, Rust pa vrne število bajtov v UTF-8, število Unicode skalarnih vrednosti in vrstic. Zraven izpiše še OS, arhitekturo in PID procesa, da se vidi, da odgovor pride iz nativnega dela.

## Zagon

Potrebuješ Rust 1.92 ali novejši (`rustup update stable`). Tauri 2.13.0 starejših različic ne podpira, z 1.82 se build ustavi pri odvisnosti `time-core`. Na macOS so potrebna še Xcode Command Line Tools, na Windows C++ Build Tools, na Linuxu `libwebkit2gtk-4.1-dev` ([uradni predpogoji](https://v2.tauri.app/start/prerequisites/)). Node.js in Tauri CLI nista potrebna, ker vmesnik nima build koraka.

```bash
git clone https://github.com/gorazdkotnik/PORA-Tauri-2.git
cd PORA-Tauri-2/src-tauri
cargo run
```

Prvi build traja nekaj minut, potem se odpre okno. Testi (v drugem terminalu, v mapi `src-tauri`):

```bash
cargo test
```

Release build:

```bash
cargo build --release --features custom-protocol
./target/release/pora-tauri-demo
```

## Uporaba

V polju je že primer `A🙂č` in v drugi vrstici `Rust`. Ko klikneš **Analiziraj v Rustu**, dobiš 12 bajtov, 8 skalarnih vrednosti in 2 vrstici. A ima 1 bajt, emoji 4, č 2, prelom vrstice 1 in Rust 4. Za primerjavo bi `"A🙂č\nRust".length` v JavaScriptu vrnil 9, ker šteje enote UTF-16.

![Uspešna analiza](docs/images/text-inspector-ok.png)

### Napaka pri prevelikem vnosu

Rust sprejme največ 16 KiB besedila v UTF-8 (`MAX_INPUT_BYTES` v `src-tauri/src/text.rs`). Meja je v bajtih, ne v številu znakov. Napako najlažje ponoviš s 4097 emojiji, ki imajo skupaj 16 388 bajtov:

```bash
python3 -c "print('🙂' * 4097, end='')" | pbcopy
```

V aplikaciji prilepi besedilo v polje in klikni gumb. Vrednosti se vrnejo na "—", spodaj pa se rdeče izpiše "Vnos presega 16 KiB v UTF-8." Sporočilo pride iz Rusta, prikaže ga blok `catch` v `ui/main.js`.

![Napaka pri prevelikem vnosu](docs/images/text-inspector-error.png)

Če `ui/` odpreš v navadnem brskalniku (npr. `python3 -m http.server 8000 -d ui`), Taurija ni in gumb je onemogočen. Iz `file://` se `main.js` ne naloži, ker je modul.

## Kako deluje

```
ui/main.js        invoke("inspect_text", { text })
  -> Tauri IPC    preveri capability (samo okno "main")
  -> main.rs      inspect_text(text)
  -> text.rs      text::inspect(text) -> Ok(...) ali Err(...)
  <- ui/main.js   rezultat ali napaka
```

Datoteke:

- `ui/index.html`, `ui/style.css`, `ui/main.js`: vmesnik in klic `invoke`
- `src-tauri/src/main.rs`: ukaz `inspect_text` in zagon aplikacije
- `src-tauri/src/text.rs`: štetje, meja 16 KiB in testi
- `src-tauri/build.rs`: iz ukaza ustvari dovoljenje `allow-inspect-text`
- `src-tauri/capabilities/main.json`: dovoljenje dodeli samo oknu `main`
- `src-tauri/tauri.conf.json`: okno, CSP in pot do `ui/`

## Kaj je odvisno od platforme

Tauri ne prinese svojega brskalnika, ampak uporabi WebView sistema: na macOS WKWebView, na Windows WebView2, na Linuxu WebKitGTK, na Androidu sistemski WebView ([Process Model](https://v2.tauri.app/concept/process-model/), [Webview Versions](https://v2.tauri.app/reference/webview-versions/)). Isti HTML in CSS torej izrišejo različni pogoni. Na mojem Macu `otool -L` pokaže, da je release build povezan na `/System/Library/Frameworks/WebKit.framework`.

V kodi se platforma vidi še tu:

- `inspect_text` vrne `std::env::consts::OS` in `ARCH`. To sta konstanti, ki ju določi prevajalnik za ciljni sistem, zato ista koda na Macu vrne `macos / aarch64`, na Windows pa npr. `windows / x86_64`. PID pa dodeli sistem ob zagonu.
- `windows_subsystem = "windows"` v prvi vrstici `main.rs` vpliva samo na Windows (brez konzolnega okna).
- CSP v `tauri.conf.json` dovoli `ipc:` in `http://ipc.localhost`, ker Tauri na Windows in Androidu za IPC uporablja `http://<shema>.localhost`, drugod pa `<shema>://localhost` ([docs.rs](https://docs.rs/tauri/2.13.0/tauri/struct.Builder.html#method.register_uri_scheme_protocol)).
- Aplikacijo je treba zgraditi na vsakem sistemu posebej, za macOS in iOS potrebuješ Mac.

## O Tauri 2

Podatki so preverjeni 5. 12. 2026.

Tauri je ogrodje za namizne in mobilne aplikacije s spletnim vmesnikom in zaledjem v Rustu. Različica 2.0 je izšla 2. 10. 2024 in je dodala podporo za Android in iOS ([Tauri 2.0](https://v2.tauri.app/blog/tauri-20/)). Zame je bil zanimiv, ker se pri njem lepo vidi, kateri del aplikacije je skupen vsem platformam in kateri ne.

### Prednosti in slabosti

Prednosti:

- Program je majhen, ker ne vsebuje brskalnika. Po uradni dokumentaciji ima minimalna aplikacija lahko manj kot 600 KB ([What is Tauri?](https://v2.tauri.app/start/)). Moj release build ima 10,3 MB, po `strip` 6,8 MB, brez optimizacij velikosti. Samostojni WebView2 ima za primerjavo več kot 250 MB ([Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)).
- Vmesnik do sistema dostopa samo prek ukazov, ki jih izrecno dovoliš s capabilities ([Capabilities](https://v2.tauri.app/security/capabilities/)).
- `Result` iz Rusta se v JavaScriptu preslika v uspešen ali zavrnjen `Promise`, zato je obravnava napak preprosta ([Calling Rust](https://v2.tauri.app/develop/calling-rust/)).
- Ena koda za Windows, macOS, Linux, Android in iOS.

Slabosti:

- Vsak sistem ima drug WebView. Na macOS se WebKit posodablja samo s sistemom, na Linuxu se WebKitGTK med distribucijami precej razlikuje ([Webview Versions](https://v2.tauri.app/reference/webview-versions/)). Vmesnik je treba preizkusiti povsod.
- Build je vezan na platformo: za macOS potrebuješ Mac, `.msi` se da narediti samo na Windows ([App Store](https://v2.tauri.app/distribute/app-store/), [Windows Installer](https://v2.tauri.app/distribute/windows-installer/)).
- Rust orodja: prvi build je počasen, najnižja različica Rusta pa se je pri 2.12 in 2.13 dvignila z 1.77.2 na 1.92 ([crates.io](https://crates.io/crates/tauri/2.13.0)). To sem opazil tudi sam, ker mi s starim Rustom ni šlo skozi.
- Mobilna podpora je mlajša, ekipa sama pravi, da razvojna izkušnja na telefonih še ni na nivoju namizne ([Tauri 2.0](https://v2.tauri.app/blog/tauri-20/)).

### Licenca

Tauri ima dvojno licenco MIT ali Apache-2.0, uporabnik izbere eno ([Cargo.toml](https://github.com/tauri-apps/tauri/blob/dev/Cargo.toml), [LICENSE.spdx](https://github.com/tauri-apps/tauri/blob/dev/LICENSE.spdx)). GitHub v svojem API-ju kaže samo Apache-2.0, ker izbere eno od obeh. Logotip ima ločeno licenco. Licenca tega repozitorija je od Taurijeve neodvisna.

### Vzdrževanje

Projekt vodi The Tauri Programme within the Commons Conservancy ([Governance](https://v2.tauri.app/about/governance/)), podjetje CrabNebula pa od leta 2023 za Tauri namenja redno zaposlene inženirje ([blog](https://v2.tauri.app/blog/partnership-crabnebula/)).

| Podatek | Vrednost | Kaj pomeni |
| --- | --- | --- |
| Zadnji commit na veji `dev` | 5. 12. 2026 ([f581294](https://github.com/tauri-apps/tauri/commit/f581294f53742d42fdea7553d5b93054d6bd7c03)) | projekt se aktivno razvija |
| Zadnja izdaja | 2.13.0, 28. 11. 2026 ([release](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.0)) | |
| Commiti v zadnjih 13 tednih | 371 | [GitHub statistika](https://api.github.com/repos/tauri-apps/tauri/stats/participation) za privzeto vejo |
| Prispevkarji | 447 (650 z anonimnimi) | vsi, ki so kdaj prispevali commit. GitHub z računi poveže samo prvih 500 e-poštnih naslovov, ostale šteje kot anonimne ([API](https://api.github.com/repos/tauri-apps/tauri/contributors?per_page=1&anon=1), [razlaga](https://docs.github.com/en/rest/repos/repos#list-repository-contributors)) |
| Zvezdice / forki | 113 580 / 4269 | zanimanje na GitHubu, ne uporaba |
| Odprti issueji in PR-ji | 1484 | GitHub jih šteje skupaj |

### Razširjenost

Koliko ljudi uporablja Tauri, javno ni objavljeno. Zadnja anketa skupnosti (2022) je imela okoli 600 odgovorov ([blog](https://v2.tauri.app/blog/tauri-community-growth-and-feedback/)). Kot približek sem zato vzel prenose in odvisne projekte. Te številke štejejo tudi CI in bote, zato niso število uporabnikov:

- crate `tauri`: 51,3 milijona prenosov skupaj, 22 milijonov v zadnjih 90 dneh ([crates.io](https://crates.io/crates/tauri))
- npm `@tauri-apps/api`: 5,6 milijona prenosov v tednu od 28. 11. do 4. 12. 2026 ([npm](https://api.npmjs.org/downloads/point/last-week/@tauri-apps/api))
- 73 774 javnih repozitorijev na GitHubu je odvisnih od crate `tauri` ([dependents](https://github.com/tauri-apps/tauri/network/dependents?package_id=UGFja2FnZS0zMjE5NzQ3NzM0))

### Časovna in prostorska zahtevnost

Gledam en klic `inspect_text`, n je dolžina besedila v bajtih (največ 16 384).

- `text::inspect` je O(n) po času in O(1) po dodatnem prostoru. `len()` je O(1), `chars().count()` in `lines().count()` gresta vsak enkrat čez niz in ne alocirata.
- Če štejem še IPC, je celoten klic O(n) po času in prostoru, ker se mora niz serializirati v JSON in ga Rust potem prebere.

Zanimivo je, da Rust preveri mejo šele, ko je niz že prenesen. Meja torej omeji obdelavo, prenosa pa ne.

Izmeril sem samo Rust del (isto štetje brez meje, release build, M2 Pro, `std::time::Instant`, povprečje več ponovitev):

| n | čas |
| ---: | ---: |
| 1 KiB | 0,75 µs |
| 4 KiB | 2,3 µs |
| 16 KiB | 9,2 µs |
| 64 KiB | 37 µs |
| 1 MiB | 595 µs |

Čas na bajt je ves čas okoli 0,57 ns, kar se ujema z O(n). Prenosa prek IPC nisem meril.

### Kje bi ga uporabil

1. Lokalna orodja za datoteke in medije, kjer podatki ostanejo na računalniku.
2. Majhni pripomočki v sistemski vrstici.
3. Interna orodja v podjetju, kjer so ukazi omejeni s capabilities.
4. Urejevalniki zapiskov, ki delajo brez povezave.
5. Programi za strojno opremo, npr. serijska vrata ali tiskalniki prek vtičnikov.
6. Razvijalska orodja, npr. SQL odjemalci.
7. Upravitelji gesel s šifrirano shrambo prek vtičnika Stronghold.
8. Aplikacije, ki z isto kodo tečejo na računalniku in telefonu.

Primere takih aplikacij sem našel na seznamu [awesome-tauri](https://github.com/tauri-apps/awesome-tauri/blob/c625de266743519d82105ff42ea46528769ec3df/README.md) in med [uradnimi vtičniki](https://v2.tauri.app/plugin/).

## Uporaba v lastnem projektu

Tauri sem zaenkrat uporabil samo v tem repozitoriju. Ideja za naprej je majhno namizno orodje za moj PORA projekt TriFlow, ki bi z enim Rust ukazom, podobnim `inspect_text`, prebralo shranjene lokacije in jih prikazalo.

## Testirano

macOS 27 na M2 Pro, Rust 1.100.1, Tauri 2.13.0. Delujejo build, testi in zagon okna. IPC (normalen klic, prevelik vnos in klic brez dovoljenja) sem preveril še s Taurijevim testnim runtimeom. Na Windows in Linuxu nisem preizkusil.
