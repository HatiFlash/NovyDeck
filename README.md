English · [Français](README.fr.md)

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="104" alt="NovyDeck logo">
  <h1>NovyDeck</h1>
  <p><strong>One open-source app for every stream deck.</strong><br>
  Animated keys, macros, profiles and plugins on Windows. No account, no subscription.</p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><img src="https://img.shields.io/github/v/release/HatiFlash/NovyDeck?label=version&color=3478f6" alt="Latest version"></a>
    <img src="https://img.shields.io/badge/Windows-10%20and%2011-3478f6" alt="Windows 10 and 11">
    <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-3478f6" alt="MIT licence"></a>
  </p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><strong>Download</strong></a> ·
    <a href="https://hatiflash.github.io/NovyDeck/">Website</a> ·
    <a href="docs/DECKS.md">Supported decks</a> ·
    <a href="https://github.com/HatiFlash/novydeck-plugins">Plugins</a>
  </p>
</div>

![The NovyDeck window: a 15-key deck in the middle, the action library on the right and the key settings below](docs/images/readme-main-en.webp)

## Drag it, done

Take an action and drop it on a key: it gets its icon right away. Drag a key onto another one to swap them. Drop an `.exe` or a shortcut on the deck and it becomes a key, with the app's icon.

![The mouse drags Play / pause and Next track from the library to two empty keys, then swaps two keys of the deck](docs/media/clips/readme-drag-en.webp)

## Keys that come alive

203 animated icons, in **Monochrome** or **iOS** style. Your own pictures, GIFs and short videos work too.

![Fourteen animated NovyDeck icons, in the Monochrome style then in the iOS style](docs/media/clips/readme-icons.webp)

## One key, a whole routine

Shortcuts, apps, text, sound, OBS, conditions, loops: put blocks together, without writing code. **Simulate** shows what would happen, without running anything.

![In the block workshop, the mouse moves a block of the macro, then starts the simulation](docs/media/clips/readme-workshop-en.webp)

## Your deck, whatever the brand

Nearly 100 models recognised: FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer and others. Keys, knobs, side screens and touch strips are all set up the same way.

![Twelve mockups drawn by NovyDeck: FIFINE D6, AJAZZ AKP153E and AKP03, Mirabox N4, XL and N1, Elgato Plus, Neo and Pedal, Corsair Galleon 100 SD, Loupedeck CT and Live](docs/images/readme-decks.webp)

| Hardware | Status |
|---|---|
| FIFINE AmpliGame D6 | **Tested**, the project's main deck |
| Elgato Stream Deck with keys | Tested in an earlier version |
| All the others | **Experimental**: known protocol, no test on the real device |

Do you own an experimental deck? Run the **deck check** and send the report in one click, even if everything works: that is what lets us validate it. [Full list (French)](docs/DECKS.md)

## A tour of the app

| | |
|---|---|
| ![Plugin store: large banner, categories and an Install button on every card](docs/images/readme-store-en.webp)<br>**Plugin store.** Home Assistant, weather, system monitor, music, YouTube, EMEET webcam, NVIDIA, Discord: 18 plugins in a signed catalogue. | ![Home Assistant plugin page: real captures, highlights and all its keys](docs/images/readme-store-detail-en.webp)<br>**Complete pages.** Real captures and the list of keys before you install. |
| ![Icon window: search, packs and animated icons](docs/images/readme-icons-en.webp)<br>**Icon library.** A search, packs, and your own pictures. | ![The AJAZZ AKP03 in NovyDeck, with its screens, buttons and knobs](docs/images/readme-knobs-en.webp)<br>**Knobs and screens.** One action for the press, one for each direction. |
| ![Import preview: one plugin will be imported, another replaced by its NovyDeck equivalent](docs/images/readme-import-en.webp)<br>**Your old profiles.** Elgato, FIFINE and Stream Dock, with a preview before importing. [Guide](docs/ELGATO.md) | ![Deck check at the Keys step: NovyDeck asks whether an unknown code comes from key 3](docs/images/readme-check-en.webp)<br>**Guided deck check.** It tests the deck and offers a repair when it knows one. [Guide](docs/TEST-PERIPHERIQUES.md) |
| ![Connect an AI window: Claude Desktop is connected, the other apps have a Connect button](docs/images/readme-ai-en.webp)<br>**An AI, if you want one.** It suggests keys, you approve them. Off by default. [Guide](docs/MCP.md) | ![Settings window: pages on the left, themes with a preview and interface size](docs/images/readme-settings-en.webp)<br>**Settings.** Light or dark theme, size, language: all in one window. |

## Next to the FIFINE software

| Same PC, same FIFINE D6 | NovyDeck 0.24.3 | FIFINE Control Deck 3.10 |
|---|---:|---:|
| Window opens in | **0.8 s** | 2.8 s |
| Installed size | **240 MB** | 931 MB |
| Memory, hidden near the clock | 355 MB | **273 MB** |
| Processor, hidden (share of one core) | 2.8% | **2.1%** |

| Only in NovyDeck | Only in FIFINE |
|---|---|
| Conditions, loops and variables in a macro | Internal deck update (firmware) |
| Simulate a macro without running anything | Mac version |
| Bring over an Elgato profile | 13 languages, not 2 |
| Nearly 100 decks from every brand | |
| Keys suggested by an AI, that you approve | |
| Public, open-source code | |

Both have OBS, sounds, GIFs, automatic profiles, a plugin store and YouTube keys (through a plugin in NovyDeck).

<details>
<summary>How we measured</summary>

On December 24, 2026, on Windows 11 with a Ryzen 7 9800X3D: 5 runs of each app, median values. Plugins are not counted, the PC's usual programs are open and the keys differ on each side. Memory is the Task Manager value, processor an average over 40 s.

With its window open, NovyDeck animates the deck on screen and uses more processor: 14.6% of one core, against 2.1%. On opening, it also plays an animation of about 1 s. The FIFINE features are those of the installed 3.10 version, with no added plugin.

</details>

## Install

1. Download `NovyDeck-0.27.0-Setup.exe` from the [latest release](https://github.com/HatiFlash/NovyDeck/releases/latest).
2. Run it. It does not need administrator rights, and your settings are kept when updating.
3. Close your deck brand's software, plug the deck in and open NovyDeck.

No deck yet? **Profiles → ••• → Demo profile (15 keys)** lets you try everything. You need 64-bit Windows 10 or 11.

## FAQ

<details>
<summary>Will an update erase my images and profiles?</summary>

No, the installer keeps them. With a portable copy, back up your data before replacing the files.
</details>
<details>
<summary>Does the import change my old software?</summary>

No. NovyDeck reads its files and makes an adapted copy.
</details>
<details>
<summary>Does NovyDeck send data on its own?</summary>

No. It works offline. The deck check report is shown to you in full, and nothing leaves without you. The same goes for plugin requests: they are sent only when you click, without your name or settings. An anonymous code keeps one PC from counting twice.
</details>
<details>
<summary>Are plugins safe?</summary>

NovyDeck checks that the downloaded file is the one in the signed catalogue. This does not guarantee that a plugin written by someone else is harmless. Compatible Stream Deck and OpenAction packages work too, except those Elgato encrypts. <a href="docs/PLUGINS-COMPATIBILITE.md">Compatibility (French)</a>
</details>
<details>
<summary>How do I stop a running macro?</summary>

With **Ctrl + Alt + F12**, at any time.
</details>
<details>
<summary>What does NovyDeck send?</summary>

If “Count my installation and my deck” is on, once a month: “one more user” and your deck model. Nothing else, and no identifier. As with anything sent over the Internet, the server sees the IP address: it is used to limit abuse and is not stored. Turn it off in **Settings → General**. <a href="tools/report-relay/statistics.js">The code that counts</a>
</details>

## Contributing

- **A problem, an idea**: [issues](https://github.com/HatiFlash/NovyDeck/issues). For a deck, use the deck check in the app.
- **Translate**: [`res/i18n/`](res/i18n) and its [guide](docs/TRANSLATING.md).
- **A plugin you miss**: “Request a plugin” in the store, no account needed.
- **Write a plugin**: [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).
- **Build** on Windows: `cargo build --release --locked`, then `cargo test --locked`.

[What's new in 0.26](docs/RELEASE-0.26.1.md) · [New in 0.26.2](docs/RELEASE-0.26.2.md) · [What was new in 0.25](docs/RELEASE-0.25.0.md) · [History](docs/HISTORY.md) · [Visual identity](docs/DESIGN.md)

## Licence

NovyDeck is created by [HatiFlash](https://github.com/HatiFlash) and distributed under the [MIT licence](LICENSE). Icons: [Phosphor](https://phosphoricons.com/) (MIT), [Simple Icons](https://simpleicons.org/) (CC0), [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) and drawings made for the project. [Third-party notices](THIRD-PARTY-NOTICES.txt)

<sub>The images come from the real NovyDeck interface, rendered off-screen with a simulated deck and sample keys. The mouse is added in editing. The AI apps and the plugins in the import preview are examples.</sub>
