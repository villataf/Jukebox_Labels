# Jukebox-Etiketten

[Italiano](README.md) · [English](README.en.md) · [Español](README.es.md) · **Deutsch** · [Français](README.fr.md) · [中文](README.zh.md) · [日本語](README.ja.md)

Version 0.7.1 · Federico Villata - 2026

Ein Programm für die Titelstreifen der Platten einer Jukebox, in genau **78 × 25 mm**, mit
Designs, Farben und Schriften im Stil der 70er, 80er und 90er Jahre. Es exportiert ein
druckfertiges Vektor-PDF. Es läuft unter Windows, macOS und Linux, auf Intel- und ARM-Prozessoren.

## So geht's

1. **Interpret** und **Titel** in die Felder schreiben (Seite A und, wenn gewünscht, Seite B).
2. Ein **Design**, die **Farben** und die **Schrift** wählen: die Vorschau ändert sich sofort.
3. Weitere Etiketten mit **➕ Neu** anlegen oder eine Liste mit **Liste importieren…** einfügen.
4. Das **Papierformat** im Ausklappmenü des Bereichs **PDF drucken** wählen, im **Hochformat** oder **Querformat**.
5. **PDF exportieren…** drücken und die Datei mit 100 % („Originalgröße“) drucken, ohne sie an die Seite anzupassen.
6. Oder **Drucken…** drücken, um die Etiketten direkt an den Drucker zu senden, ebenfalls in genauer Größe.

## Was es kann

- Felder für **Interpret**, **Titel Seite A** und **Titel Seite B** (optional); auf Wunsch alles in Großbuchstaben.
- Zwei Aufteilungen: ein Interpret für beide Seiten oder ein Interpret pro Seite
  (Titel A, Interpret A, wiederholter Text in der Mitte, Interpret B, Titel B, wie die Etiketten von damals).
- 24 Designs aus den 70ern, 80ern und 90ern, darunter knallbunte, inspiriert von italienischen
  Jukebox-Etiketten der 80er: Fliegende Platte, Harlekin, Zweifarbig, Sommersegel, Glücksrad,
  Perforiertes Ticket, Jukebox-Feld, Sternenfestival, Sonnenstrahlen, Ska-Karos, Pop-Blitz,
  Windjacke.
- **Quadratisches Foto**: ein quadratisches Feld links mit einem eigenen Bild
  (PNG, JPG, WebP, BMP oder GIF, mittig zugeschnitten).
- 23 Farbpaletten und 24 Retro-Schriften, frei kombinierbar; die Titel können eine andere Schrift
  als die Interpreten haben. Namen auf Chinesisch und Japanisch werden mit Noto Sans SC geschrieben.
- Zu lange Texte werden automatisch kleiner, damit sie auf das Etikett passen.
- Etikettenliste: hinzufügen, duplizieren, löschen, umsortieren, eine eingefügte Liste importieren.
  Formate: `Interpret - Titel A / Titel B`, `Interpret; Titel A; Titel B` und, mit einem Interpreten pro Seite,
  `Interpret A - Titel A | Interpret B - Titel B` oder `Interpret A; Titel A; Titel B; Interpret B`.
- Papierformate, aus einem Ausklappmenü gewählt:

  | Papier | Größe | Etiketten pro Blatt, Hochformat | Querformat |
  |---|---|---|---|
  | A3 | 297 × 420 mm | 39 | 36 |
  | A4 | 210 × 297 mm | 18 | 18 |
  | A5 | 148 × 210 mm | 6 | 8 |
  | A6 | 105 × 148 mm | 4 | 3 |
  | Letter | 216 × 279 mm | 18 | 18 |
  | Ein Etikett pro Seite | 78 × 25 mm | 1 | 1 |

  Jedes Blatt lässt sich im Hoch- oder Querformat verwenden.
  Auf den Blättern haben die Etiketten 4 mm Abstand, mit Schnittmarken an den Ecken.
  Abstand, grauer Rand und Anzahl der Kopien je Etikett sind einstellbar.
- Die Blattvorschau blättert durch die Seiten, wenn es mehr als eine gibt.
- Oberfläche in Dunkelgrau/Schwarz oder im Tagmodus; Sprachen: Italienisch, Englisch, Spanisch,
  Deutsch, Französisch, Chinesisch, Japanisch.
- **Neues Projekt** löscht alle Etiketten auf einmal (nach einer Rückfrage).
- Projekte speichern und öffnen; die Arbeit bleibt auch nach dem Schließen erhalten. Ein Projekt
  speichert den Speicherort des Bildes, nicht das Bild selbst: wird die Datei verschoben, neu wählen.
- **Direktdruck** mit der Schaltfläche **Drucken…**: das Druckfenster der App öffnet sich mit einer **Vorschau** jeder Seite (mit den Pfeilen blättern), dem Drucker (bereits auf den Standarddrucker eingestellt), der Anzahl der Kopien, dem Papierformat und der Ausrichtung. Unter Windows gibt es außerdem eine Schaltfläche für den Windows-Druckdialog mit den erweiterten Druckereinstellungen; unter macOS und Linux geht das Blatt an das Drucksystem (CUPS).
- **Schrift laden…**: fügt eine .ttf- oder .otf-Schrift hinzu, die nicht in der App enthalten ist, zum Beispiel **Bell Bottom Laser** (von Lorvad, Shareware: nicht enthalten, weil ihre Lizenz die Weitergabe nicht erlaubt). Die App merkt sie sich und zeigt sie bei den anderen Schriften; **Diese Schrift entfernen** entfernt sie.
- **Updates**: beim Start prüft die App, ob es auf [GitHub](https://github.com/villataf/Jukebox_Labels/releases) eine neuere Version gibt, und fragt, ob sie heruntergeladen werden soll (**Herunterladen**, **Später**, **Diese Version überspringen**). Die passende Datei für dein System wird im Browser heruntergeladen.

## Kompilieren

```
cargo build --release
```

Für die anderen Plattformen und Prozessoren (Intel und ARM):

| System | Intel | ARM |
|---|---|---|
| Windows | `x86_64-pc-windows-msvc` | `aarch64-pc-windows-msvc` |
| macOS | `x86_64-apple-darwin` | `aarch64-apple-darwin` |
| Linux | `x86_64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` |

`rustup target add <target>`, dann `cargo build --release --target <target>` auf dem passenden
System. Die Datei `.github/workflows/build.yml` baut alle sechs Versionen auf GitHub.
Unter Linux werden die Bibliotheken `libgtk-3`, `libxkbcommon` und `libwayland` benötigt.

Die oben links angezeigte Version ist die aus `Cargo.toml`.

## Symbol

Das Symbol (eine Vinylplatte hinter einem Jukebox-Etikett) ist in `src/icon.rs` gezeichnet;
die Dateien liegen in `assets/icon`: `icon.ico` (Windows), `icon.icns` (macOS) und PNGs von 16 bis 1024 px.

- **Windows**: `build.rs` bettet es bei jedem Kompilieren mit Name und Version in die `.exe` ein.
- **macOS**: `cargo install cargo-bundle`, dann erstellt `cargo bundle --release` die `.app` mit Symbol.
- **Linux**: `cargo bundle --release --format deb` erstellt das Paket mit Symbol, oder
  `assets/icon/icon-256.png` als `jukebox-etichette.png` nach `~/.local/share/icons` und
  `assets/linux/jukebox-etichette.desktop` nach `~/.local/share/applications` kopieren.
- Zum Ändern: `src/icon.rs` bearbeiten und das Programm mit `--make-icons assets/icon` starten.

## Befehlszeilenoptionen

- `--screenshot datei.png` öffnet das Fenster, zeichnet es und speichert ein Bild davon.
- `--export-pdf datei.pdf` erstellt ohne Fenster ein PDF mit den Beispiel-Etiketten.
- `--gallery datei.png` speichert ein Bild mit allen Designs.
- `--make-icons ordner` erzeugt die Symboldateien neu.
- `--font datei.ttf` lädt beim Start eine Schrift (nur zum Testen, sie wird nicht gespeichert).
- `--check-update [Version]` prüft sofort, ob es eine neuere Version gibt.
- `--fake-update Version` zeigt das Update-Fenster, zum Ausprobieren.
- `--print` öffnet sofort das Druckfenster mit der Vorschau.
- `--lang it|en|es|de|fr|zh|ja`, `--day` und `--image foto.jpg`, um beim Start eine Sprache,
  den Tagmodus und das Foto-Design auszuprobieren.

## Schriften

Die Schriften in `assets/fonts` stammen von Google Fonts: SIL Open Font License (`OFL.txt`) und,
für Permanent Marker, Special Elite und Ultra, Apache 2.0 (`APACHE-LICENSE.txt`).

Bell Bottom Laser ist nicht enthalten: sie wird mit **Schrift laden…** hinzugefügt.
