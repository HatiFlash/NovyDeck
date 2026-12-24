English · [Français](README.fr.md)

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="110" alt="NovyDeck logo">
  <h1>NovyDeck</h1>
  <p><strong>The open source app that runs your deck, whatever its brand.</strong><br>
  Animated keys, macros, profiles and plugins on Windows. No account, no subscription.</p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><strong>Download</strong></a> ·
    <a href="https://hatiflash.github.io/NovyDeck/">Website</a> ·
    <a href="docs/DECKS.md">Recognised decks</a> ·
    <a href="https://github.com/HatiFlash/novydeck-plugins">Plugins</a>
  </p>
</div>

![NovyDeck main window: a 15-key deck, the action library on the right and the key settings at the bottom](docs/images/readme-main-en.webp)

## At a glance

- **Your deck, drawn as it really is.** NovyDeck recognises nearly 100 models from FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer and others, with their knobs, screens, levers and touch strips. [See what has been tested](#hardware).
- **Keys that come alive.** 203 animated icons, your own pictures, GIFs or short videos.
- **One click or a whole routine.** Shortcuts, apps, sound, OBS, text, conditions and loops, without writing code.
- **Your old profiles, brought over.** From Elgato Stream Deck, FIFINE Control Deck and Stream Dock apps.
- **A plugin store.** Home Assistant, weather, system monitor, music and more.
- **On your PC.** The app works offline, and its code is open.

## Drag it, done

Take an action from the library and drop it on a key: it gets its icon right away. Then turn the keys on at the top of the window. You can also drop an `.exe` or a `.lnk` shortcut: NovyDeck creates the launch action and uses the app's icon.

![Three playback actions are dragged from the library to empty keys, and each key gets its icon](docs/media/clips/readme-drag-en.gif)

## What's new in 0.24

| | |
|---|---|
| **Live deck** | The animations of the deck also play in the app |
| **Widgets** | Time, date, processor, memory, disk and battery on a key or a side screen |
| **Plugin store** | A moving banner, real captures on every page, animated keys for all NovyDeck plugins |
| **Deck check** | Screens, knobs, side screens and gestures, repairs, report sent in one click without a GitHub account |
| **Interface** | One settings window, a clearer key panel, natural movements |
| **Speed** | Smooth page changes and less work at rest |
| **AI** | Claude, ChatGPT / Codex or Cursor connected in one click |

[Everything new in 0.24.0](docs/RELEASE-0.24.0.md) · [Fixes in 0.24.2](docs/RELEASE-0.24.2.md) · [Earlier versions](https://github.com/HatiFlash/NovyDeck/releases)

## Every control, not only the keys

A knob has three actions: press, one step left, one step right. Buttons, levers, side screens and touch strips are set up the same way. A side screen can also show a widget: time, date, processor, memory, disk or battery. You can choose a deck and prepare it before plugging it in.

![The AJAZZ AKP03 in NovyDeck, with its six screens, three buttons and three knobs; one step right on the first knob turns the volume up](docs/images/readme-knobs-en.webp)

![Twelve mockups drawn by NovyDeck: FIFINE D6, AJAZZ AKP153E and AKP03, Mirabox N4, XL and N1, Elgato Plus, Neo and Pedal, Corsair Galleon 100 SD, Loupedeck CT and Live](docs/images/readme-decks.webp)

## Icons that move

The icon stays still, then moves when you press the key: the envelope opens, the lamp lights up, the die rolls. Choose the **Monochrome** or **iOS** style in the settings. Your own images always come first.

![Fourteen animated NovyDeck icons, in the Monochrome style then in the iOS style](docs/media/clips/readme-icons.gif)

| iOS style on the deck | Icon library |
|---|---|
| ![The same deck with iOS style icons on coloured backgrounds](docs/images/readme-main-ios-en.webp) | ![Icon picker: search, packs and animated icons with their states](docs/images/readme-icons-en.webp) |

## The block editor

Build a macro block by block: shortcuts, apps, text, sound, windows, OBS, delays, conditions, loops, variables and plugin actions. **Simulate** shows what would happen without running anything.

![Block editor: a five-block macro, the library on the left and the block properties on the right](docs/images/readme-workshop-en.webp)

## An AI to help, if you want one

An optional assistant can suggest blocks or keys from a sentence, with a local AI or your own app. NovyDeck finds Claude Desktop, Claude Code, ChatGPT / Codex and Cursor: **Connect** writes the setting and checks the link, then you reopen the app. Nothing is on to begin with, and you approve every suggestion. [MCP guide](docs/MCP.md)

| Connect an AI | Settings |
|---|---|
| ![Connect an AI window: Claude Desktop is linked, the other apps have a Connect button](docs/images/readme-ai-en.webp) | ![Settings window: pages on the left, themes with previews and interface size](docs/images/readme-settings-en.webp) |

## Getting started

On first launch, NovyDeck looks for your deck and your old profiles, then shows each part of the window. You can skip all of it, and start it again from **Settings → General**.

| Setup assistant | Interface tour |
|---|---|
| ![First step of the assistant: deck, old profiles, tour and language choice](docs/images/readme-welcome-en.webp) | ![The tour highlights the action library and explains how to drag an action](docs/images/readme-tour-en.webp) |

**Coming from other software?** NovyDeck fits your pages, folders, multi-actions, dials and icons to your deck. Before importing, a preview tells you whether each plugin is already installed, copied, replaced by an equivalent or impossible to bring over, and why a key will be missing. [Import guide (French)](docs/ELGATO.md)

**A key does not respond?** The deck check finds your model, tests screens, keys and gestures, and suggests a repair when it knows one. At the end, one click sends the report, without a GitHub account. It is public, and you can read it first. [Deck check guide (French)](docs/TEST-PERIPHERIQUES.md)

| Import preview | Guided deck check |
|---|---|
| ![Import preview: three plugins, one imported, one replaced by a NovyDeck equivalent, one impossible to import](docs/images/readme-import-en.webp) | ![Deck check at the Keys step: NovyDeck received an unknown code and asks whether it came from key 3](docs/images/readme-check-en.webp) |

## Plugins

The store is in the **Plugins** tab: Home Assistant, System monitor, Clock, Counter, Now Playing, Weather, OLED Saver and more. NovyDeck also accepts compatible, unencrypted Stream Deck and OpenAction packages. [Plugin compatibility (French)](docs/PLUGINS-COMPATIBILITE.md)

| Store | Plugin page |
|---|---|
| ![Plugin store: a large moving banner, categories and an Install button on every card](docs/images/readme-store-en.webp) | ![Home Assistant plugin page: real captures, highlights and every key it adds](docs/images/readme-store-detail-en.webp) |

NovyDeck checks that the downloaded file is the one from the catalogue. This does not guarantee that a plugin written by someone else is safe.

## Fast

| Interface compute time | Version 0.23.5 | Version 0.24.0 |
|---|---:|---:|
| Draw one frame of the main page | 61 to 76 ms | **3 ms** |
| Open a page for the first time | 930 to 1090 ms | **74 ms** |
| Return to a page already seen | 900 ms | **3 ms** |

<sub>Measured with a test build on Linux, under a Windows emulation that mostly inflates the 0.23.5 figures. The gap is smaller on a real PC. To run it again: the `perf_report` test with the `NOVYDECK_PERF` variable.</sub>

### Compared with the FIFINE software

| Same PC, same FIFINE D6, 5 runs of each | NovyDeck 0.24.2 | FIFINE Control Deck 3.10 |
|---|---:|---:|
| Window opens in | **0.74 s** | 2.8 s |
| Installed size | **240 MB** | 931 MB |
| Processes of the software | **1** | 10 |
| Memory, hidden near the clock | 354 MB | **265 MB** |
| Processor, hidden (share of one core) | 8.9% | **1.8%** |

| Features | NovyDeck | FIFINE Control Deck |
|---|---|---|
| Conditions, loops and variables in a macro | **Yes** | No |
| Simulate a macro without running anything | **Yes** | No |
| Bring over an Elgato profile | **Yes** | No |
| Supported decks | **Nearly 100 models, all brands** | FIFINE's own |
| An AI can suggest keys, you approve | **Yes** | No |
| Public, free code | **Yes** | No |
| OBS, soundboard, folders, GIFs and videos | Yes | Yes |
| Profile that follows the open app | Yes | Yes |
| Plugin store | Yes, 14 plugins in a signed catalogue | Yes |
| Built-in YouTube keys (chat, viewers) | No | **Yes** |
| Deck firmware update | No | **Yes** |
| Mac version | No | **Yes** |
| Languages | 2 | **13** |

<sub>Measured on December 24, 2026 on Windows 11 with a Ryzen 7 9800X3D. Median values, without the plugins, with the PC's usual programs open and different keys on each side. Memory: as shown by Task Manager. Processor: average over 40 s. On opening, NovyDeck also plays an animation of about 1 s. FIFINE features: as found in the installed 3.10 version, with no added plugin.</sub>

## Install

1. Download `NovyDeck-0.24.2-Setup.exe` from the [latest release](https://github.com/HatiFlash/NovyDeck/releases/latest).
2. Run the installer. It does not need administrator rights and keeps your settings when updating.
3. Close the brand's software (FIFINE Control Deck, Elgato Stream Deck, Stream Dock), plug in your deck and open NovyDeck.

No deck yet? **Profiles → ••• → Demo profile (15 keys)** lets you try everything.

## Hardware

| Hardware | Status |
|---|---|
| FIFINE AmpliGame D6 | Tested, the project's main deck |
| Elgato Stream Deck with keys | Tested in an earlier version; driver reworked in 0.23.5 |
| Elgato Neo, Plus, Plus XL, Studio and Pedal; Corsair Galleon 100 SD | **Experimental** |
| AJAZZ, Mirabox, Mars Gaming, Soomfon, Redragon, VSDinside and similar decks | **Experimental** |
| Ulanzi D200; Loupedeck Live, Live S and CT; Razer Stream Controller and Controller X | **Experimental** |

"Experimental" means that NovyDeck follows a protocol documented by public projects, without a test on the real device. Do you own one of these decks? Run the deck check and send the result, even if everything works: that is what lets us validate it. The [full list (French)](docs/DECKS.md) gives USB identifiers, known limits and sources.

NovyDeck runs on 64-bit Windows 10 and 11. macOS, Linux and encrypted Elgato plugins are not supported.

## FAQ

**Will an update overwrite my images and profiles?** No, the installer keeps them. With a portable copy, back up your data before replacing the files.

**Does the import change my old software?** No. NovyDeck reads its files and makes an adapted copy.

**Does the deck check send data on its own?** No. The whole report is shown to you, and nothing leaves without you.

**Can I stop a running macro?** Yes, with **Ctrl + Alt + F12**, at any time.

## Contributing

- A problem or an idea: [issues](https://github.com/HatiFlash/NovyDeck/issues). For a deck, use the deck check in the app.
- Translate: [`res/i18n/`](res/i18n) and its [guide](docs/TRANSLATING.md).
- Write a plugin: [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).
- Build on Windows with the repository's Rust toolchain: `cargo build --release --locked`, then `cargo test --locked`. The installer also needs Inno Setup.
- Learn more: [history](docs/HISTORY.md) and [visual identity](docs/DESIGN.md).

## Author and licence

NovyDeck is created and maintained by [HatiFlash](https://github.com/HatiFlash), and distributed under the [MIT licence](LICENSE). Icons: [Phosphor](https://phosphoricons.com/) (MIT), [Simple Icons](https://simpleicons.org/) (CC0), [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) and drawings made for the project. See the [third-party notices](THIRD-PARTY-NOTICES.txt).

<sub>All images come from the NovyDeck interface, rendered off-screen with a demo profile. No deck was plugged in; the one in the deck check and the AI apps are simulated, and the plugins in the import preview are examples.</sub>
