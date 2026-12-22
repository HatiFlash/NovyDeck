English · [Français](README.fr.md)

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="100" alt="NovyDeck logo">
  <h1>NovyDeck</h1>
  <p>Make your stream deck yours: keys, profiles, macros and plugins in an open-source Windows app.</p>
  <p><a href="https://hatiflash.github.io/NovyDeck/">Website</a> · <a href="https://github.com/HatiFlash/NovyDeck/releases/latest">Latest published release</a></p>
</div>

![NovyDeck 0.23.5 dark-theme main window with the 15-key demo profile, action library and key inspector, in English](docs/images/v0235-main-en.png)

<sub>Real off-screen Windows UI capture of NovyDeck 0.23.4 (2160 × 1350, Monochrome icon style, demo profile; no physical deck connected).</sub>

[Watch the existing presentation film (MP4)](docs/media/novydeck-demo.mp4) · [Film poster](docs/media/novydeck-demo-poster.png). This earlier film includes a 3D illustration of the D6 as well as real interface captures; it is not a new 0.23.4 trailer.

## What you can do

- **Customize keys and drop apps:** place actions, images, animated GIFs or short videos on LCD keys; drag and drop a `.exe` or `.lnk` shortcut directly onto a key to create a launch action and extract its Windows icon automatically. Profiles contain pages and folders, and can switch with the foreground application.
- **Build macros visually:** in the Block Workshop, combine shortcuts, apps, audio, windows, conditions, delays and plugin actions. Preview and simulate before running real actions.
- **Control sound and streaming:** switch audio outputs, change app or device volume, and use media, OBS and Discord actions. Available outputs and connected services determine what actually works.
- **Extend with plugins:** import compatible unencrypted Stream Deck/OpenAction packages or browse the opt-in community catalogue. Plugin behavior depends on the installed version and its own configuration.
- **Use a local assistant or MCP:** review proposals before they touch a key. Optional local AI is off by default; MCP changes require approval. [MCP guide (French)](docs/MCP.md).

| Drop an app (.exe / .lnk) onto a key | Inspect blocks in the Workshop |
|---|---|
| [![NovyDeck 0.23.4 real UI clip: dragging notepad.exe and a Paint.lnk shortcut onto empty keys with automatic Windows icon extraction](docs/media/clips/v0234-drop-app-en.gif)](docs/media/clips/v0234-drop-app-en.mp4) | [![NovyDeck 0.23.4 real UI clip: stepping through macro blocks and properties in the Block Workshop](docs/media/clips/v0234-workshop-en.gif)](docs/media/clips/v0234-workshop-en.mp4) |

<sub>Real off-screen Windows UI harness clips of 0.23.4 (click any GIF to open the full H.264 MP4).</sub>

| Key inspector with an animated GIF key | Block Workshop |
|---|---|
| ![NovyDeck 0.23.4 key inspector showing the animated equalizer GIF key selected on the 15-key demo profile](docs/images/v0234-inspector-gif-en.png) | ![NovyDeck 0.23.4 Block Workshop editing a 5-step macro with block properties](docs/images/v0234-workshop-en.png) |

## Icon styles and key animations

NovyDeck 0.23.4 adds **Monochrome** (default) and **iOS-style** base artwork alongside matching animated icon packs. Choose the icon style in Settings; your own key images stay yours. Version 0.23.5 brings the animated packs to 185 icons and adds a per-key background color for the iOS style. The base artwork draws on [Phosphor Icons](https://phosphoricons.com/) (MIT) and [Simple Icons](https://simpleicons.org/) (CC0), alongside project-specific SVGs. Interface icons also use [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0); see [third-party notices](THIRD-PARTY-NOTICES.txt).

| Monochrome style (default) | iOS style |
|---|---|
| ![NovyDeck 0.23.4 main window with Monochrome base icon style](docs/images/v0234-main-mono-en.png) | ![NovyDeck 0.23.4 main window with iOS-style base icons](docs/images/v0234-main-ios-en.png) |

[![NovyDeck 0.23.4 real UI clip: switching between Monochrome and iOS icon styles in Settings](docs/media/clips/v0234-icon-style-en.gif)](docs/media/clips/v0234-icon-style-en.mp4)

<sub>Real off-screen Windows UI harness clip of 0.23.4: opening Settings and toggling Monochrome ↔ iOS (click for MP4).</sub>

| Settings → Icon style | Icon picker (local packs & animated icons) |
|---|---|
| ![NovyDeck 0.23.4 Settings dialog showing the Icon style selector](docs/images/v0234-settings-icons-en.png) | ![NovyDeck 0.23.4 Icon picker showing base pack and extended local icon library](docs/images/v0234-icon-picker-en.png) |

| Monochrome animation preview | iOS-style animation preview |
|---|---|
| ![Standalone prototype preview of Monochrome audio-output icon morph, not a recording of NovyDeck](docs/media/clips/v0234-audio-animation-preview-mono.gif) | ![Standalone prototype preview of iOS-style audio-output icon morph, not a recording of NovyDeck](docs/media/clips/v0234-audio-animation-preview-ios.gif) |

<sub>These **animation previews** are standalone prototype assets (1.2 s GIFs) showing the audio-output morph sequence (monitor → headphones → speakers), not a recording of an audio switch inside NovyDeck or on a physical deck.</sub>

## Hardware and requirements

| Device / platform | Status |
|---|---|
| FIFINE AmpliGame D6 (15 keys) | Supported and tested; primary device |
| Elgato Stream Deck (keys) | Tested in an earlier version; driver reworked in 0.23.5 |
| Elgato Neo, Plus, Plus XL, Studio, Pedal; Corsair Galleon 100 SD | **Experimental**, not tested on hardware |
| AJAZZ, Mirabox, Mars Gaming, Soomfon, Redragon, VSDinside and other Mirabox-based decks | **Experimental**, not tested on hardware |
| Ulanzi D200; Loupedeck Live, Live S, CT; Razer Stream Controller and Controller X | **Experimental**, not tested on hardware |
| Windows 10 / 11, 64-bit | Supported |
| macOS / Linux | Not supported |
| Encrypted Elgato plugins | Not supported |

Close FIFINE Control Deck before connecting a D6: it can hold exclusive USB access. [Report an untested device](https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml); NovyDeck offers an anonymized report preview in the app.

The [full deck list](docs/DECKS.md) (in French) gives the recognised USB identifiers, known limits and the public projects the information comes from. "Experimental" means the protocol follows those projects and has not been tried on the real device.

![Deck mockups drawn by NovyDeck: the keys, screens, knobs, levers and buttons of each model](docs/images/decks-0235.png)

<sub>Mockups rendered by the NovyDeck 0.23.5 interface with no deck connected. Settings → Device → Displayed deck lets you prepare a deck before plugging it in.</sub>

## Install and try it

1. Get `NovyDeck-0.23.5-Setup.exe` from the [latest published release](https://github.com/HatiFlash/NovyDeck/releases/latest). Check the actual version there; a development branch is not an installer release. The `.sha256` and `.sig` assets allow authenticated in-app updates; GitHub also provides source archives for the tag.
2. Install per-user without administrator rights. Your configuration, assets and plugins are preserved across installer updates.
3. Open NovyDeck. To explore without changing existing profiles, use **Profiles → ••• → Demo profile (15 keys)**. Drag an action from the library onto a key, drop a `.exe`/`.lnk` onto a key, or open the Workshop.

The app can run offline. The plugin store connects to GitHub only after your consent; it verifies the listed download fingerprint, which is **not** a guarantee that third-party code is safe.

## Plugins

The separate [NovyDeck plugin project](https://github.com/HatiFlash/novydeck-plugins) includes **Home Assistant**, **System Monitor**, Clock, Counter, Now Playing OLED Saver and **Weather**, subject to the catalogue and installed versions. Home Assistant controls require service configuration; screenshots of fixtures do not prove access to a live account. Plugin actions can be placed on keys or in Workshop blocks. See [plugin compatibility](docs/PLUGINS-COMPATIBILITE.md) before importing third-party plugins.

| Plugin store | Plugin page |
| --- | --- |
| ![NovyDeck 0.23.5 plugin store with a featured plugin, categories and an Install button on each card](docs/images/v0235-store-en.png) | ![NovyDeck 0.23.5 Home Assistant plugin page with its picture, highlights, keys, requirements and security checks](docs/images/v0235-store-detail-en.png) |

## FAQ

**Can I use it without a device?** Yes: explore the demo profile and editor; a UI preview is not a hardware test.

**Will it overwrite my images and profiles?** Updating the installer is intended to preserve profiles, media and plugins. Keep your own backup before replacing portable files; your custom key images take precedence over generated icons.

**Does the assistant run actions without asking?** Proposals need review and approval. Simulation does not run real plugin commands.

**Where are older changes?** [Version history (0.15–0.19)](docs/HISTORY.md), [release notes](https://github.com/HatiFlash/NovyDeck/releases) and [visual design](docs/DESIGN.md).

## Contribute and build

File reproducible issues or hardware reports in [Issues](https://github.com/HatiFlash/NovyDeck/issues); translations live in [`res/i18n/`](res/i18n) ([translation guide](docs/TRANSLATING.md)). Plugin contributions are documented in the [plugin repository](https://github.com/HatiFlash/novydeck-plugins). For a Windows source build with the repository's Rust toolchain: `cargo build --release --locked` and `cargo test --locked`. Creating an installer also requires Inno Setup.

## License

NovyDeck is [MIT licensed](LICENSE). Third-party artwork and dependencies keep their respective licenses: Phosphor MIT, Simple Icons CC0, IconPark Apache 2.0. See [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) and the resource notices. No proprietary plugin binaries or encrypted archives are distributed in this repository.
