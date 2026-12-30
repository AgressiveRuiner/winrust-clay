[Русский](README.md) · [English](README.en.md)

# Clay: temă întunecată pentru WinRust

Fundal aproape negru, panouri gri și accent teracotă. Culorile sunt luate din aspectul întunecat al aplicației Claude. Este o temă făcută de un fan, fără legătură cu Anthropic sau cu autorii WinRust.

![Culorile temei](palette.svg)

## Program de instalare

**[Descărcați WinRust-Clay-Setup.exe](https://github.com/AgressiveRuiner/winrust-clay/releases/latest)** pentru Windows 11 și WinRust 0.9.0.

<img src="loader/docs/ro.png" width="480" alt="Fereastra programului: părți cu bife și butoanele Anulează și Instalează">

Porniți fișierul, lăsați bifele dorite și apăsați „Instalează”. Programul descarcă restul din aceeași versiune și verifică sumele de control. Dacă WinRust nu este instalat, descarcă versiunea 0.9.0 de pe pagina autorilor și deschide programul lor de instalare.

| Parte | Ce se schimbă |
|---|---|
| Programe îmbunătățite | Bară pe toată lățimea sub o fereastră maximizată, clipboard și [PS5 Upload](https://github.com/phantomptr/ps5upload) în insula dinamică, reglaj de volum fluid, Manager dispozitive cu căutare, câmpuri de căutare noi |
| Tema „Argilă” pentru bară | Dock flotant, plăci pentru pictograme, insulă dinamică |
| Toate dosarele în exploratorul WinRust | Dosarele se deschid acolo chiar dacă un program apelează Windows Explorer. Desktopul rămâne cum este |
| Windows | Culori, pictograme pentru dosare, discuri și fișiere, scurtături de pe desktop, fundal, Terminal, Git Bash și mpv |
| Programe | [ClipCopilot](https://github.com/AgressiveRuiner/clipcopilot), [TextCopilot](https://github.com/AgressiveRuiner/textcopilot), [ClayPanel](https://github.com/AgressiveRuiner/clay-panel), [Leveler](https://github.com/AgressiveRuiner/leveler), [SharkPult](https://github.com/AgressiveRuiner/sharkpult) |

**Revenirea.** Bifați părțile și apăsați „Anulează”. Fișierele și setările vechi se salvează înainte de prima schimbare. Ce ați schimbat mai târziu dumneavoastră sau o actualizare WinRust rămâne neatins.

**Bine de știut**

- Fișierele nu sunt semnate, deci SmartScreen va avertiza: „More info”, apoi „Run anyway”.
- Programele WinRust și pictogramele de sistem cer drepturi de administrator. Windows întreabă o singură dată.
- Modificările se potrivesc doar cu WinRust 0.9.0; pe altă versiune programul refuză să le instaleze. După instalare, WinRust întreabă înainte de actualizare: o versiune nouă înlocuiește programele îmbunătățite cu ale sale.
- Anulați totul înainte de a elimina WinRust.

Codul programului este în dosarul [loader](loader), codul programelor îmbunătățite în [ramura plus-v090](https://github.com/AgressiveRuiner/WinRust/tree/plus-v090). GitHub construiește versiunea și, înainte de publicare, instalează totul pe un Windows curat cu WinRust 0.9.0 real și revine la starea inițială.

Mai jos este descrisă instalarea manuală a fiecărei părți.

## Doar tema

WinRust nu are interfață în română, așa că numele butoanelor sunt date în engleză.

1. Copiați tot codul:

   ```text
   WINRUST-LOOK-1:0JPQu9C40L3QsAlub3JtYWwJMTAwCWJnPTE5MTkxOTtsaW5lPTMwMzAzMDtob3Zlcj0yQTJBMkE7YWN0aXZlPTQwNDA0MDthY2NlbnQ9RDk3NzU3O3RleHQ9RUZFRkVGO2RpbT05QzlDOUM7
   ```

2. Deschideți setările barei WinRust, secțiunea „Saved looks”.
3. Alegeți „Import a look from code”, lipiți codul și apăsați Enter.
4. Alegeți „Глина” din listă.
5. În setările WinRust deschideți „Personalization” și dezactivați „Aurora background”, altfel fereastra de setări păstrează fundalul colorat.

Ca să puteți reveni, apăsați mai întâi „Save what is on screen now”.

Tema schimbă culorile barei, ale meniului Start, ale setărilor și ale celorlalte programe WinRust. Programele cu stil propriu rămân neschimbate. Pentru Windows există un script separat, mai jos. Pictogramele secțiunilor din setări și ale programelor își păstrează culorile.

## Dock flotant

Codul de mai sus setează bara obișnuită. Pentru dock flotant folosiți:

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0L_Qu9Cw0LLQsNGO0YnQuNC5INC00L7Quglkb2NrCTEwMAliZz0xOTE5MTk7bGluZT0zMDMwMzA7aG92ZXI9MkEyQTJBO2FjdGl2ZT00MDQwNDA7YWNjZW50PUQ5Nzc1Nzt0ZXh0PUVGRUZFRjtkaW09OUM5QzlDOw
```

Dacă dock-ul acoperă partea de jos a ferestrelor maximizate, deschideți setările barei, dezactivați ascunderea automată și activați „Windows stop above the floating dock”.

## Accent verde

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0LfQtdC70ZHQvdGL0Lkg0LDQutGG0LXQvdGCCW5vcm1hbAkxMDAJYmc9MTkxOTE5O2xpbmU9MzAzMDMwO2hvdmVyPTJBMkEyQTthY3RpdmU9NDA0MDQwO2FjY2VudD0zM0I5M0I7dGV4dD1FRkVGRUY7ZGltPTlDOUM5Qzs
```

Toate cele trei variante sunt și în [clay.txt](clay.txt), pentru „Import looks from a file…”.

## Windows

Scriptul [windows.ps1](windows.ps1) dă ferestrelor obișnuite Windows aceleași culori: mod întunecat, bare de titlu gri închis, selecție și linkuri teracotă. Descărcați-l și rulați-l din folderul lui:

```powershell
powershell -ExecutionPolicy Bypass -File windows.ps1
```

Nu are nevoie de drepturi de administrator și schimbă doar setările contului dumneavoastră. Culorile vechi sunt păstrate; comanda aceasta le readuce:

```powershell
powershell -ExecutionPolicy Bypass -File windows.ps1 -Restore
```

## Terminal, Git Bash și mpv

Scriptul [apps/apps.ps1](apps/apps.ps1) pune aceleași culori în programele ale căror setări permit acest lucru: Windows Terminal, Git Bash și playerul mpv (versiunea 0.38 sau mai nouă). Programele care lipsesc sunt sărite:

```powershell
powershell -ExecutionPolicy Bypass -File apps.ps1
```

Nu sunt necesare drepturi de administrator. Comanda de mai jos readuce setările vechi, dar se pierd și modificările făcute în aceste fișiere după instalare:

```powershell
powershell -ExecutionPolicy Bypass -File apps.ps1 -Restore
```

## Pictogramele de pe desktop

Programul din [icons](icons) redesenează pictogramele comenzilor rapide în același stil: plăci închise egale, cu un semn deschis, fiecare program în nuanța lui calmă. Se schimbă doar pictograma comenzii rapide, programele rămân neschimbate. Aveți nevoie de [Rust](https://rustup.rs):

```powershell
git clone https://github.com/AgressiveRuiner/winrust-clay
cd winrust-clay\icons
cargo run --release -- apply
```

`cargo run --release -- apply --public` într-o consolă de administrator schimbă desktopul comun. Comenzile vechi sunt păstrate, iar `restore` în loc de `apply` le readuce.

`cargo run --release -- arrow` într-o consolă de administrator recolorează săgeata de pe comenzile rapide, pentru toți utilizatorii. `arrow --restore` o readuce pe cea veche. Explorer poate arăta săgeata nouă abia după următoarea conectare.

`cargo run --release -- system` în aceeași consolă schimbă folderele, unitățile, Coșul de reciclare, Acest PC și Rețea. Fișierele Windows rămân neatinse: se schimbă doar setările care indică pictograma. Setările vechi sunt păstrate, iar `system --restore` le readuce. `cargo run --release -- files` schimbă pictogramele tipurilor de fișiere (.txt, .pdf, .html, arhive etc.), doar pentru dvs. și fără drepturi de administrator; `files --restore` le readuce.

Folderele care conțin ceva sunt desenate mare de Windows cu propria imagine a conținutului. `cargo run --release -- folders` repară asta pentru folderele de pe desktop și nu cere drepturi de administrator. Înapoi: `folders --restore`.

## Imagini de fundal

![Imaginile de fundal „Straturi” și „Roata”](wallpaper/preview.jpg)

Două variante în 4K (3840×2160): [„Straturi”](wallpaper/plasty-4k.png), foi de lut tăiate, și [„Roata”](wallpaper/krug-4k.png), urme de degete pe roata olarului. Descărcați imaginea, faceți clic dreapta pe ea și alegeți setarea ca fundal pentru desktop.

Pentru altă dimensiune de ecran le desenează [render.py](wallpaper/render.py). Are nevoie de Python cu numpy, scipy, numba și pillow:

```powershell
python render.py plasty plasty.png 2560 1440
```

Licență: [MIT](LICENSE).
