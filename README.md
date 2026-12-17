English · [Français](README.fr.md)

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="120" alt="NovyDeck logo">
  <h1>NovyDeck</h1>
  <p>Open-source Windows software for stream decks: keys, macros, media and plugins, without the official software. Tested on the FIFINE AmpliGame D6 and the Elgato Stream Deck.</p>
  <p><a href="https://hatiflash.github.io/NovyDeck/">Explore the NovyDeck website</a></p>
  <p>
    <img src="https://img.shields.io/badge/Release-v0.23.4-3478F6.svg" alt="Release v0.23.4">
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22C58B.svg" alt="MIT license"></a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-555.svg" alt="Windows 10/11">
  </p>
</div>

![NovyDeck 0.19.5 main interface with demo profile](docs/images/v0195-main-en.png)

<sub>Actual interface capture (v0.19.5, dark theme) rendered off-screen at 2560 × 1600 with the demo profile; no device connected.</sub>

## Presentation video

[![Watch the NovyDeck presentation film](docs/media/novydeck-demo-poster.png)](docs/media/novydeck-demo.mp4)

A 40-second presentation film in 1920 × 1080 at 60 fps with sound, made with Remotion and three.js. It features a 3D D6 deck, actual interface captures and synthesized music. The published film was produced outside this repository.

## Demo clips

Short captures of the v0.19.5 interface (French UI; click any preview to open the MP4 video).

| Block workshop (French UI) | ON/OFF key (French UI) | Profiles and pages (French UI) |
|---|---|---|
| [![Block workshop demo clip (French UI)](docs/media/clips/v0195-workshop-fr.gif)](docs/media/clips/v0195-workshop-fr.mp4) | [![ON/OFF key demo clip (French UI)](docs/media/clips/v0195-onoff-fr.gif)](docs/media/clips/v0195-onoff-fr.mp4) | [![Profiles and pages demo clip (French UI)](docs/media/clips/v0195-profiles-fr.gif)](docs/media/clips/v0195-profiles-fr.mp4) |
| Adding actions and disabling a block. | Toggling state and icon. | Switching pages and profiles (demo profiles). |

## What's new in 0.23.4

Added dedicated, model-driven device chassis support for the **AJAZZ AKP153E rev. 2 (0300:3010)**: 15 mechanical LCD keys (3×5) plus its right-hand vertical side display (three 82×82 addressable zones mapped to BAT 16–18). Each side zone can be selected and edited directly on the device view (text, size, background colour, image) with live preview and per-page persistence, while non-addressable auxiliary displays are shown as clearly marked read-only hardware zones. See the [0.23.4 release notes](docs/RELEASE-0.23.4.md).

## What's new in 0.23.3

Home Assistant automatic icons now take priority over the plugin's generated runtime image (while keeping percentage titles overlaid and custom user images first). The Home Assistant Brightness +/− key draws a live bulb and progress ring from the exact brightness level (`setFeedback`, or `"NN %"` title fallback) with a top-right `+` / `−` direction badge, using GIFs only as a fallback; a short tap flips the up/down direction and holding adjusts brightness. Exact live updates require the Home Assistant plugin with `setFeedback` (otherwise `"NN %"` titles are used); keys in `"toggle"` mode are unchanged. See the [0.23.3 release notes](docs/RELEASE-0.23.3.md).

## What's new in 0.23.2

Home Assistant keys that inherited the plugin manifest icon now display their automatic animated face in both the editor preview and on the deck. Existing profiles are not rewritten; an unrelated custom image, symbol or explicit state face keeps priority. See the [0.23.2 release notes](docs/RELEASE-0.23.2.md).

## What's new in 0.23.1

Home Assistant plugin keys now get an automatic animated icon (bulb for brightness, with a dimming clip for “down”, colour temperature and light toggles; plug, fan, shutter, lock, thermostat, scene… by entity or service) whenever the key has no image of its own. Custom images, state faces and existing profiles are never changed. See the [0.23.1 release notes](docs/RELEASE-0.23.1.md).

## What's new in 0.23.0

The audio switch key can now cycle through up to three outputs (headphones, speakers, earbuds). Only connected outputs are visited; a disconnected one is skipped and picked up again when it reappears. New earbuds artwork and four animated transitions are included. The editor can add or remove the third output, set a custom title and image per output, and keep a device selected while unplugged (shown as not connected). See the [0.23.0 release notes](docs/RELEASE-0.23.0.md).

## What's new in 0.22.7

The application-volume key no longer shows a generic window or a coloured square behind the logo: when an app is detected, only its logo appears on a dark disc, for every application face variant. Before detection, the center stays empty (generic face) or keeps the variant's own pictogram. See the [0.22.7 release notes](docs/RELEASE-0.22.7.md).

## What's new in 0.22.6

The application-volume gauge fills progressively without a generic pictogram: its center stays empty until the app is detected, then displays only its logo. Previous page, next page and folder back keys now have animated outline-style faces. See the [0.22.6 release notes](docs/RELEASE-0.22.6.md).

## What's new in 0.22.5

Page and folder zoom-pop starts from empty faces without previewing destination icons, with at least eight steps at 12 fps and the exact final image. Custom audio-switch faces remain visible when audio state is unknown, and application logos fit inside the volume-gauge ring. For smoother animation, choose 60 fps in Preferences → Animations; existing 12 fps settings remain unchanged. See the [0.22.5 release notes](docs/RELEASE-0.22.5.md).

## What's new in 0.22.4

Up to 60 fps with adaptive page transitions, responsive volume gauges without a macro-execution ring on deck, automatic application icons and animated default action icons. See the [0.22.4 release notes](docs/RELEASE-0.22.4.md).

## What's new in 0.22.3

Zoom-pop page and folder transitions, improved audio labels and transition diagnostics, plus directional badges, synchronized audio gauges and opt-in accelerating single-key controls. See the [0.22.3 release notes](docs/RELEASE-0.22.3.md).

## What's new in 0.22.2

Smooth deck-wide page and folder transitions, an optional animated headphones ↔ speakers audio switch, and a Convergence intro adapted to supported grids and image sizes. See the [0.22.2 release notes](docs/RELEASE-0.22.2.md).

## What's new in 0.22.1

The new “Convergence” startup animation spans all 15 keys and settles into the actual key faces in about 1.8 seconds. It runs once per application launch, can be disabled under Preferences > Animations, and is skipped when “Reduce animations” is enabled. A key press interrupts it; if the animation worker falls behind, it switches to every other frame. See the [0.22.1 release notes](docs/RELEASE-0.22.1.md).

## What's new in 0.22.0

Key animations add value overlays, status effects and page transitions, with a reduced-motion option. The icon picker adds 123 animated icons in eight packs; optional automatic audio icons follow device switches and app/master volume. See the [0.22.0 release notes](docs/RELEASE-0.22.0.md).

## What's new in 0.21.3

Smoother window: the configuration comparison no longer copies or serializes the configuration on every frame, waiting animations are capped, GIF previews follow their real timing, and background work and autosave run outside the UI lock. Also adds the advanced `NOVYDECK_PRESENT_MODE` option, the `NOVYDECK_FRAME_STATS` diagnostic, and a journal line for update verification. See the [0.21.3 release notes](docs/RELEASE-0.21.3.md).

## What's new in 0.21.2

Reliability fixes: plugin macros and actions (such as the automatic OLED Saver) are no longer cancelled by repeated device waiting, the Disconnect button cleans up fully, automatic rules replay their branch when they become valid again, and the Automatically tooltip is clearer. See the [0.21.2 release notes](docs/RELEASE-0.21.2.md).

## What's new in 0.21.1

Automatic path fixes: suspending the automation (edit, pending apply) no longer resets it or doubles an action in flight, removed keys no longer leave stale state, and the plugin-state journal is quieter. See the [0.21.1 release notes](docs/RELEASE-0.21.1.md).

## What's new in 0.21.0

Plugins can now declare typed live states (boolean, number or text), with searchable entity choices, freshness handling and a live `True` / `False` / `Unknown` preview in the Workshop's `Plugin state` condition. The Workshop separates **On press** (manual steps) from **Automatically** (an independent `If… else` rule); the `When a plugin state changes` trigger uses the automatic path, running ON when the rule becomes true and OFF after a successful automatic ON when it becomes false or unknown. Unknown never starts ON, and automatic OFF does not undo a manually owned state. For a conditional OLED Saver setup, install the OLED Saver and a compatible state-reporting plugin separately if available, select the reporting plugin's declared state in the automatic condition, put compatible OLED Saver ON and OFF actions in the two branches if the installed plugin exposes them, then add the plugin-state-change trigger. Keep any manual toggle in **On press**. Plugin availability and setup depend on the plugin; no particular plugin archive or version is implied. Automated unit and headless UI tests cover these software paths; physical hardware and real plugin behavior have not been tested for 0.21.0 (Windows CI is green). The first-party plugin batch 1.2.5 (Home Assistant 1.5.0, OLED Saver 1.1.2, PC Activity 0.1.0) accompanies this release. See the [0.21.0 release notes](docs/RELEASE-0.21.0.md).

## What's new in 0.20.0

Opt in to “Hold to accelerate” on app and device volume keys: a click changes volume by 1%, holding accelerates and releasing stops the adjustment. The target is captured when the hold begins; stopping, pausing, navigating away, changing profiles, disconnecting, or importing/exporting cancels it. Existing keys behave as before until this option is enabled. Plugins can now open temporary dynamic folders with Back on key 1, up to 12 choices per page, Previous/Next navigation and a maximum of 200 choices; the original profile is restored on exit. These capabilities are needed for Home Assistant plugin 1.3.0 (±1% brightness on hold, effect/option/scene choices and scene folders). Validated with automated tests, Windows CI and a VM bench with simulated Home Assistant; not yet tested on a physical deck or a real Home Assistant server. See the [0.20.0 release notes](docs/RELEASE-0.20.0.md).

## What's new in 0.19.6

The audio switch key no longer gets stuck on “Audio unavailable” after a temporary Windows error: it recovers automatically and only shows the message when a configured audio device has genuinely been missing for about 3 seconds. State transitions are recorded in `logs/novydeck.log`, and security updates have been applied to dependencies. See the [0.19.6 release notes](docs/RELEASE-0.19.6.md).

## What's new in 0.19.5

The Workshop no longer stays stuck on “Autosaving…” when a plugin re-sends identical settings, so triggers and key presses are no longer refused as “editing in progress”. Switching audio output redraws only the audio key: other plugin keys no longer flash. The journal is now also written to `logs/novydeck.log` next to `config.json` (rotation, secrets masked), with bounded plugin error logs and an “Open log folder” button. See the [0.19.5 release notes](docs/RELEASE-0.19.5.md).

## What's new in 0.19.4

Plugin actions in Workshop blocks now start monitoring on the active page. Home Assistant Automatic state can select the ON/OFF action from its sensor edge; the ON/OFF block is available in the Workshop library, and plugin actions have descriptive labels in the ON/OFF editor. See the [0.19.4 release notes](docs/RELEASE-0.19.4.md) for validation and limitations.

## What's new in 0.19.3

### Signed updates and plugin catalogue

- **Updates are signed**: before downloading an installer, NovyDeck checks an Ed25519 signature of its version and SHA-256 made with a key kept outside GitHub. A missing or wrong signature stops the update; nothing is downloaded or launched.
- **The plugin catalogue is signed**: the store refuses a catalogue whose signature does not match ("Unsigned or modified catalogue: store unavailable").
- **Code quality**: the whole code base is formatted with `cargo fmt`, and CI now checks formatting and runs Clippy.

See the [0.19.3 release notes](docs/RELEASE-0.19.3.md).

## What's new in 0.19.2

### Hardening: plugins, secrets, downloads

- **Plugins can no longer freeze the interface**: settings sent by plugins are saved at most every 500 ms (and on exit), each plugin is limited to 50 messages per second, and settings received while you are editing a key are applied afterwards instead of being lost.
- **Secrets stay private**: the OBS password is now encrypted with Windows (DPAPI) — an old plain-text password is re-saved encrypted automatically; MCP answers hide plugin settings and any password, token or secret field; profile export leaves secrets out by default ("Export without secrets").
- **Safer downloads**: plugin import limits count the bytes actually extracted, and the update installer's SHA-256 is checked again right before it starts.
- **Clearer store badges**: "Antivirus: nothing detected" instead of "Scanned", and a warning for plugins that ship an unsigned native executable.
- **Build and reporting**: GitHub actions pinned, Inno Setup version pinned and checked, dependency advisories checked in CI, and a [security policy](SECURITY.md) with private vulnerability reporting.

See the [0.19.2 release notes](docs/RELEASE-0.19.2.md).

## What's new in 0.19.1

### Home Assistant moves to the plugin, safer plugins

- **Home Assistant is now handled by the [Home Assistant plugin](https://github.com/HatiFlash/novydeck-plugins/tree/main/first-party/plugins/com.novydeck.homeassistant.sdPlugin) (1.1.1 or later)**. Its **Automatic state** action follows an entity live (operator, value, "for N seconds", trigger at startup), updates the key image without pressing it and runs the key on real changes. The built-in Home Assistant connection, the "Home Assistant state" trigger and the Home Assistant condition of 0.19.0 are removed: your preferences still load, the old triggers are dropped and keys that still use the old condition are listed once in a notice (no automatic conversion).
- **Plugin authentication**: a native plugin can only register if its connection comes from a process NovyDeck launched itself (Windows Job check); any other local process is refused and logged.
- **Plugin-triggered keys**: every refused `novydeckTrigger` is logged with its reason (unknown context, pause, editing, rate limit…), and macro ↔ plugin loops are blocked.
- **Plugin global settings**: `plugin-settings.json` is written atomically with a `.bak` copy; an unreadable file is reported and never overwritten.

See the [0.19.1 release notes](docs/RELEASE-0.19.1.md). Not tested against a live Home Assistant server or a physical deck.

## What's new in 0.19.0

> Replaced in 0.19.1: these features now live in the Home Assistant plugin.

### Real-time Home Assistant triggers

- **Connection**: in Settings, enter your Home Assistant address and a long-lived access token. NovyDeck connects over WebSocket and listens to state changes live; the token is stored encrypted with Windows DPAPI. You can also reuse the address and token of the Home Assistant plugin (it is not modified).
- **Trigger "Home Assistant state"**: pick an entity (with filter), optionally an attribute, a comparison (Equal / Different...) and a value. "For (seconds)" waits until the condition has held for that long (0 = immediate). It can also fire at startup if the condition is already true.
- **Key image follows the mode**: trigger option. The key (or another key of your choice, e.g. a single "OLED Saver" key) shows its "active" image (2nd state of "Adapt the key to two states") while the mode is active — between the trigger firing and the return action — and its "inactive" image otherwise, including during the countdown. At startup and after a reconnection the image reflects the real state without running the action (unless "Also trigger at startup" is checked). While Home Assistant is disconnected the last image stays with the "HA ×" badge. Global pause blocks actions, but the image keeps following the real state. The state is kept in memory: the profile is not rewritten on disk. Without an "active" image the UI tells you.
- **OLED scenario**: (1) on the OLED key, enable the two-state option and add the images of "When true" (active) and "Otherwise" (inactive); (2) create a "Home Assistant state" trigger on the key that starts the OLED saver, using your presence sensor, the "For" duration you want and a return key; (3) tick "Key image follows the mode" (and pick the display key if needed).
- **Return action**: a second key can be triggered when the condition becomes false again.
- **Key badge**: the key can show the state (countdown, triggered, disconnected).
- **Home Assistant condition**: also available in the If / else and Wait until blocks of the Workshop.

See the [0.19.0 release notes](docs/RELEASE-0.19.0.md). Not yet covered by screenshots; not tested against a live Home Assistant server.

## What's new in 0.18.2

- Custom plugin-key icons stay visible on the deck, plugin relaunches use bounded backoff, and shutdown/sign-out no longer starts plugins or shows their crash dialogs. See the [0.18.2 release notes](docs/RELEASE-0.18.2.md).

## What's new in 0.18.1

- Two-state keys driven by a plugin state (e.g. RivaTuner OSD) now show your **Off** face instead of being stuck on the base icon when the plugin state is unknown; presses toggle On/Off until the plugin reports its real state. See the [0.18.1 release notes](docs/RELEASE-0.18.1.md).

## What's new in 0.18.0

- **Sliding tabs** in the inspector, library and Settings.
- **Drag & drop with a floating card** that follows the pointer, dives into the key and pops; dropping outside sends it back.
- **Block Workshop** blocks slide aside, glide to their new place and pop on drop.
- Settings, "Recent activity", deck pages and the key bounce are now clearly animated. Everything can be turned off with **Interface animations**.

![0.18.0 sliding inspector tabs, French UI, off-screen Windows harness frames](docs/images/v018-tabs-fr.gif)

![0.18.0 drag & drop card dropped on a key, French UI, off-screen Windows harness frames](docs/images/v018-drag-fr.gif)

![0.18.0 Block Workshop reordering, French UI, off-screen Windows harness frames](docs/images/v018-atelier-fr.gif)

These animations are rendered from real window frames by the Windows test harness, not filmed on a connected deck. See the [0.18.0 release notes](docs/RELEASE-0.18.0.md).

## What's new in 0.17.0

- **Deck colour:** eight shades (original black, graphite, white, silver, midnight blue, red, green, pink) or any custom colour, in **Settings › General**. Existing configurations stay black.
- **Larger preview** of the deck, with the key inspector still fully usable below it.
- **Collapsible "Recent activity"** panel, folded into a single line.
- **Subtle animations:** keys brighten on hover and bounce on click, panels and colour changes fade in. They can be turned off with **Interface animations** and follow the Windows animation setting.

![0.17.0 deck preview with a custom purple colour, French UI, off-screen Windows UI capture](docs/images/v017-deck-color-free-fr.png)

![0.17.0 white deck preview, French UI, off-screen Windows UI capture](docs/images/v017-deck-white-fr.png)

![0.17.0 collapsed Recent activity panel, French UI, off-screen Windows UI capture](docs/images/v017-activity-collapsed-fr.png)

These are off-screen UI captures from the Windows test harness, not tests on a connected deck. See the [0.17.0 release notes](docs/RELEASE-0.17.0.md).

## What's new in 0.16.1

- **No more green badge after a plugin action:** when a plugin reports success (for example RivaTuner OSD), the key no longer shows a green check badge for one second. Error alerts are still shown.
- **Tidier Plugins tab:** the **Plugin store** button sits at the top, followed by installed plugins. The three import options and *Refresh* are grouped in a single **Import…** menu, and technical status text is gone.
- **Clearer ON/OFF (toggle) key editor:** two side-by-side cards, **First press** and **Second press**, each with its own Add / Edit / Remove / Replace buttons above its block list. Existing keys are unchanged.

![0.16.1 ON/OFF key editor with First press and Second press cards, French UI, off-screen Windows UI capture](docs/images/v0161-onoff-cards-fr.png)

![0.16.1 Plugins tab with the store button and the Import menu, French UI, off-screen Windows UI capture](docs/images/v0161-plugins-tab-fr.png)

These are off-screen UI captures from the Windows test harness (French interface), not tests on a connected deck. See the [0.16.1 release notes](docs/RELEASE-0.16.1.md).

## What's new in 0.16.0

### Hardware ON/OFF key fixes (Stream Deck)

Pressing an ON/OFF or toggle key on a physical deck no longer renders a persistent red dot (the internal state badge overlay "1/2" has been eliminated from hardware rendering). In addition, key presses immediately and atomically update only the targeted key face without a full-deck re-upload, removing the brief transient flash of the default NovyDeck logo.

### Block Workshop redesign and fluid drag-and-drop

The Block Workshop features improved ergonomics and modern visuals:
- Clean grab handle with a 2×3 round-dot grid, avoiding missing-character glyph boxes.
- Neutralized accidental text selection blue highlighting during drag operations.
- Dedicated ghost card tracking the cursor and a dashed "Drop here" placeholder parting cards dynamically.
- Compact cards with category color pills and left borders, semibold titles, and single-line summaries.
- Clearly labeled Toggle (**STATE 1 · ON**, **STATE 2 · OFF**), If/Else, and Repeat branches with vertical connector lines and collapsible chevrons displaying block counts.

![0.16.0 Block Workshop compact cards and branches in English dark theme, off-screen Windows UI capture](docs/images/v016-workshop-cards-en.png)

### Instant search, favorites, and plugin integration

The block library includes an instant accent-insensitive search bar (with magnifying glass and clear button ×), a **Favorites** section to star frequently used blocks (saved to user preferences), and grouped plugins with manifest icons and a direct in-card "Settings" button.

![0.16.0 Block Workshop library with search and favorites in English, off-screen Windows UI capture](docs/images/v016-workshop-library-en.png)

These are off-screen UI captures from the Windows test harness, not tests on a connected deck. See the [0.16.0 release notes](docs/RELEASE-0.16.0.md).

## What's new in 0.15.1

### ON/OFF actions directly in the key inspector

Select a key on the main screen, open **Action**, and turn on **ON/OFF actions**. The existing short-press steps become **Action 1**. Choose the **Action 2** tab and select a shortcut or another action there—no Workshop visit required. Alternate presses run Action 1 and Action 2. The **Appearance** tab's two-state display changes the key's visuals, not its actions. Advanced sequences can still be edited in the Workshop; root navigation and keys with attached plugins cannot be converted in this simplified editor.

![0.15.1 Action 2 configured with F10 in the English main inspector, off-screen Windows UI capture](docs/images/v0151-onoff-en.png)

### Workshop block menus restored

The **…** menu now opens on both root and nested blocks. Use **Delete** to remove the selected block without deleting its neighbors or other branch; the menu and drag handle are no longer covered by the card-selection hit area.

![0.15.1 nested Workshop block menu showing Delete, off-screen Windows UI capture](docs/images/v0151-workshop-en.png)

These are off-screen UI captures from the Windows test harness, not tests on a connected deck. See the [0.15.1 release notes](docs/RELEASE-0.15.1.md).

## What's new in 0.15.0

### A clearer deck header and library

On the main deck screen, the header now labels whether key actions are running or paused. The library names its **Templates** and **Saved** sections directly.

![0.15.0 English main screen showing the deck header and library](docs/images/v015-main-en.png)

### More room in the key inspector

Select a key to view its action steps in the inspector; the layout keeps initial steps visible at compact and HiDPI sizes. The **Appearance** tab remains scrollable for its controls. The **Background and shadow behind the title** option has existed since 0.13.0; its clearer square checkbox is part of this 0.15.0 polish.

![0.15.0 English key inspector, including the Appearance tab](docs/images/v015-appearance-en.png)

### Assistant conversations and reviewable proposals

From an empty key, choose **Ask the assistant** to open **Workshop → Assistant**. Requests and replies appear in conversation order. A recognized proposal shows its block count and a structured preview, including nested branches; you must review and choose **Add** or **Apply** before it changes the key. Built-in deterministic rules remain available without an AI model. An optional local AI model can handle requests beyond those rules; it is not universal plugin comprehension, and plugin actions/settings are validated rather than assumed. No particular model or successful hardware behavior is implied.

![0.15.0 English assistant proposal and structured preview; the French example request is offline test-fixture data](docs/images/v015-assistant-en.png)

The separate clarification view shows the assistant asking which plugin/action is meant. It uses the offline SoundPad test fixture, not a real installed plugin; this does not demonstrate real plugin comprehension.

![0.15.0 English plugin clarification question using an offline SoundPad test fixture](docs/images/v015-question-en.png)

## What's new in 0.14.0

### Direct block editing in the Workshop

Open a key, then choose **Workshop → Simple**. Drag a block by its handle to reorder it or nest it in a **Then**, **Else** or **Repeat** branch. Hold **Ctrl** while dragging to duplicate it; press **Esc** to cancel. **Undo** and **Redo** cover edits, and dragging near a panel edge autoscrolls. Click a block to edit it in the **Properties** panel.

![Workshop blocks and Properties panel in the English UI, with French sample data from the test fixture](docs/images/v014-workshop-en.png)

### Refreshed What's new cards and honest progress

From **Settings → About**, check for updates. The update offer and **What's new** window present the release notes in readable cards; the install dialog separates download, SHA-256 verification, installation and relaunch. Progress remains indeterminate when no reliable byte count is available—NovyDeck never displays a guessed percentage.

| Update offer | What's new |
| --- | --- |
| ![0.13.0 to 0.14.0 update offer, English offline fixture](docs/images/v014-update-en.png) | ![0.14.0 release notes, English off-screen capture](docs/images/v014-whats-new-en.png) |

### Assistant and installed plugin actions

In **Workshop → Assistant**, describe the action you want. The local assistant uses installed plugin manifests to identify actions and asks which plugin, action or target you mean when the request is ambiguous. It refuses to invent private inspector settings; configure those in the plugin's own inspector. This is not universal plugin comprehension, and no block is inserted until you review and apply the proposal. A local AI model is needed for requests beyond the built-in rules.

## What's new in 0.13.0

### Safer physical folder navigation

Opening a folder and returning to the home page must consume the navigation gesture instead of triggering the key at the same position in the destination. Physical key tracking now survives page synchronization and ignores repeated down reports until release.

### Responsive key feedback

HID key events explicitly wake the interface for processing instead of waiting for an unrelated repaint. The LCD preview cache also tracks the title-overlay choice. This fixes the tested software paths; no physical D6 latency measurement is claimed, and plugin updates still depend on the plugin's response.

### Text without an added background

In a key's **Appearance** tab, clear **Background and shadow behind the title** (Fond et ombre derrière le titre) to keep only the title over your image. Existing profiles retain their current appearance by default. The saved setting applies to the preview and the image sent to the device.

| Background enabled | Background disabled |
| --- | --- |
| ![Title with its background, off-screen English capture](docs/images/v013-text-overlay-on-en.png) | ![Title without its background, off-screen English capture](docs/images/v013-text-overlay-off-en.png) |

### A scrollable Add action menu

In the key inspector's **Action** tab, the **Add** menu now has a bounded height and scrolls to the final action, including compact windows and HiDPI.

![Add action menu scrolled to its final entry](docs/images/v013-action-menu-en.png)

### Wallpaper Engine Stop / Play

Update the separate Wallpaper Engine plugin to **1.0.6** in the store, then choose **Stop / Play (all screens)** from its installed actions. One key alternates Stop and Play, without removing the separate commands or Pause / Play. It uses shared **local command state**, not a live reading of Wallpaper Engine. The first press sends Stop; failed commands do not flip the state. Updating NovyDeck does not automatically update this plugin.

![Wallpaper Engine Stop Play settings, offline English inspector capture](docs/images/v013-wallpaper-stopplay-en.png)

Screenshots use generated demo media or an offline inspector, not the user's profile. Checks use the Windows lab and inert fixtures, not a physical deck or a real Wallpaper Engine installation. See the [0.13.0 release notes](docs/RELEASE-0.13.0.md).

## What's new in 0.12.0

### Google Home state selector for blocks

In **Workshop**, select a Google Home control action block. Its properties offer **On**, **Off** or **Toggle** (Allumer, Éteindre, Basculer) for the state at press time. An existing brightness setting remains intact and is edited in the plugin inspector; an unconfigured block is not changed just by opening its properties.

### Choosing a group

From the selected block's **Plugin settings** (Réglages du plugin), use **Control → Group** (Commander → Groupe) in the plugin inspector to choose devices. Back in block properties, NovyDeck shows the selected device count. Settings are saved separately for each block; changing the state keeps the selected targets. This off-screen test capture uses an offline Google Home demo fixture (its action is named “Compteur”), not an installed plugin or a live account.

![Google Home demo block with press-state selector and two-device group, English test capture](docs/images/googlehome-block-properties-en.png)

### Plugins remain separate

OLED Saver and SignalRGB are not installed automatically with NovyDeck. Install or update compatible plugins separately when needed, subject to their availability and prerequisites. These UI tests do not establish any effect on Google Home devices, displays or physical decks. See the [0.12.0 release notes](docs/RELEASE-0.12.0.md).

## What's new in 0.11.1

### Store plugin updates

Version 0.11.0 rejected official archives whose manifest has no root-level `UUID` field. The previous version therefore remained installed and **Update** stayed active after confirmation. Replacement now accepts their canonical `{id}.sdPlugin` folder **only when the identity and version match**. SHA-256 checks, backups, local-data protection and rollback remain in place. The app rereads the committed plugin before showing **Up to date**; it does not report a failed update as successful. On the lab VM, public Home Assistant 1.0.3 and Google Home 1.0.5 archives upgraded temporary 1.0.2 and 1.0.4 fixtures. Neither the user's PC/plugins nor the physical D6 were touched.

### Readable plugin store

The card grid adapts to window width and HiDPI, limits its column count, separates versions from security badges and prevents labels from collapsing into vertical letters. Off-screen layout checks cover 2614 × 1534 and 1366 × 768 in both languages.

![Reflowed plugin store, off-screen test capture](docs/images/v0111-store-en.png)

## What's new in 0.11.0

### Plugin updates and removal

Open the **Plugin Store** to compare the installed and available versions. **Update** asks for confirmation, checks the archive and replaces only the selected plugin with a backup/rollback path; downgrades are refused. **Uninstall** reports keys and blocks that use it and asks for confirmation. The profiles, references, images and configuration are not deleted; unavailable actions can be reassigned after reinstalling. The installed plugin list is compact and each entry expands independently.

![Installed and available versions in the store](docs/images/v011-management-store-en.png)
![Installed plugin removal and confirmation](docs/images/v011-management-local-en.png)

### A browsable plugin library and real block settings

In the **Workshop**, the plugin action picker groups actions by installed plugin and category, with scrolling for compact windows and HiDPI. Click a plugin action block or its **Plugin settings** button to open that action's native plugin inspector. Each block has its own settings, including new blocks; the settings are saved and restored without copying another key. This requires a plugin that actually provides a Property Inspector.

![Plugin block with its settings control](docs/images/v011-plugin-block-properties-en.png)

### Plugin-reported ON/OFF faces

In a key's **Appearance**, choose a direct plugin action or a plugin block as the state source, then set separate ON and OFF labels/images. The UI distinguishes a **confirmed** plugin report from a **local** state; when no valid report exists it falls back to the base face instead of falsely claiming OFF. User-selected key images take precedence and existing profiles are not rewritten. The Google Home and Wallpaper Engine plugins need their **1.0.5** updates to emit the new state signals; the 1.0.4 installations are left untouched until you choose to update.

![Confirmed ON face and source selector](docs/images/v011-plugin-state-on-en.png)
![Separate state image controls](docs/images/v011-plugin-state-editor-en.png)

### Testing a direct plugin action

**Test for real** also supports a key with a single direct plugin action (no macro blocks). It retains the explicit confirmation and execution delay; **Simulate** still sends no plugin command. No physical D6, Google account or Wallpaper Engine installation was exercised by the automated tests.

## What's new in 0.10.1

### Cleaner deck header

The header of the deck stage was redrawn: the profile name and the help line now sit inside the rounded card with proper margins (a long profile name is shortened with "…" and shown in full in a tooltip), and page navigation is a single grouped control on the right, with crisp drawn arrows that highlight on hover and are greyed out when there is only one page. In low windows the header gets more compact so the keys stay large.

![Redesigned deck header with grouped page navigation](docs/images/redesign-dark.png)

### English interface fixes

The Undo button now reads **Undo** (it said "Cancel"), and library categories (**System**, **Media**…), step names in the key inspector and the **Add** step menu are translated.

## What's new in 0.10.0

### A redesigned interface

NovyDeck has a new visual design, inspired by Linear, Raycast, Figma and the Stream Deck, still rendered natively in Rust with egui. The layout you know stays the same (navigation on the left, deck and key inspector in the middle, action library on the right); everything else was redrawn:

- **The deck is the hero.** No more blue neon glow: a graphite chassis with a soft drop shadow, on a rounded stage. Keys are calmer, light up on hover and show the selected key with an accent ring.
- **Calmer controls.** Secondary buttons no longer have outlines and brighten on hover; only the main action of each area (**Simulate**, **Use on key**) is highlighted. In small windows, Undo and Redo shrink to icon buttons.
- **A clearer key inspector.** A header with the key preview, its name and a status badge; underlined **Action / Appearance / Advanced** tabs with the **Short press / Long press** switch on the same line; steps shown as cards.
- **A cleaner action library.** Flat rows with a highlight bar on the selected item, semibold names and a details card.
- **A real design system.** Deeper, less saturated colours in all four themes (your current theme changes too), Segoe UI Semibold for titles, small spaced capitals for section labels, a 4-pixel spacing grid, consistent radii, soft shadows on menus, and short hover transitions that turn off with **Reduce animations**.

Your profiles, key images, macros and plugins are untouched, and the images sent to the device do not change.

| Dark theme | Light theme |
|:--:|:--:|
| ![Redesigned NovyDeck interface, dark theme](docs/images/redesign-dark.png) | ![Redesigned NovyDeck interface, light theme](docs/images/redesign-light.png) |

## What's new in 0.9.3

### Security badges in the plugin store

Open **Library → Plugins → Plugin store**. Each plugin now shows up to three badges: **Official** (published by NovyDeck), **Scanned** (the exact archive passed the automatic check) and **Tested by NovyDeck** (that exact version was tried by hand). The check runs on GitHub, with no manual step, every time the catalogue changes and every week: Microsoft Defender plus a static inspection of the archive (executables and signatures, risky scripts, manifest, licence and source). A plugin whose scan needs review shows a warning, also highlighted in the install confirmation. The **Security** section of each plugin page explains the badges. A scan reduces risk; it cannot rule it out completely.

| Store with badges | Security section of a plugin page |
|:--:|:--:|
| ![Plugin store with Official, Scanned and Tested badges](docs/images/plugin-store.png) | ![Security section explaining the badges](docs/images/store-security.png) |

### Official plugins 1.0.2: logos and cleaner settings

The seven NovyDeck plugins each have their own logo, and their settings pages were redesigned: one language at a time (following NovyDeck), grouped cards, clear help and number checks. The settings window is smaller, titled with the plugin and action, and attached to NovyDeck. The System Monitor reads the CPU temperature when Windows exposes it and shows "N/A" when a sensor is unavailable. Update them from the plugin store.

![New logos and settings pages of the official plugins](docs/images/official-plugins.png)

### Quieter updates and polish

- Updating from inside NovyDeck no longer opens a black console window (the 0.9.2 → 0.9.3 update is still started by 0.9.2 and may show it one last time).
- Secondary windows (Settings, About, AI assistant…) stay centered and can no longer be dragged around.
- ON/OFF keys keep their state when you switch pages during the session.
- Remaining French texts in the English interface are translated; plugin keys show readable plugin and action names.

See the [release notes](docs/RELEASE-0.9.3.md).

## What's new in 0.9.2

### Two images for a key: ON / OFF

Choose a key, open **Appearance → Show two key states → Switch: change on each press**, then select an image separately for **On** and **Off** using **Choose an image…** or the gallery. A short physical press alternates the two images while running the key's normal action; a configured long press does not change the image. The key starts **Off** when NovyDeck opens or when you switch pages or profiles. Existing single-image keys are unchanged.

| On (green key) | Off (orange key) |
|:--:|:--:|
| ![On image selected in Appearance, English interface](docs/images/key-toggle-on-en.png) | ![Off image selected in Appearance, English interface](docs/images/key-toggle-en.png) |

### Other fixes

The **Windows and shortcuts** dialog stays centered and cannot be dragged. The status bar, block editor title and simulation journal now respect the selected English language. Official plugins 1.0.1 remove dark boxes around key text; CPU and RAM screenshots use measurements from a Windows build runner (unavailable GPU data is still shown as unavailable).

## What's new in 0.9.0

### Plugin store

Open **Library → Plugins → Plugin store**. The store is a page of the app, like the block editor: search, filter by category, open a plugin to read its description, see its screenshots and requirements, then click **Install**. The archive is downloaded only after your confirmation and its SHA-256 fingerprint is checked before import.

| Store | Plugin page |
|---|---|
| ![NovyDeck plugin store with official and open-source plugins](docs/images/plugin-store.png) | ![Plugin page with screenshots and Install button](docs/images/plugin-store-detail.png) |

Available today: seven **official NovyDeck plugins** — Clock, Counter, System Monitor, Now Playing, OLED Saver, Home Assistant and **Google Assistant Command** (control your Google Home devices with a written command such as “turn on the living room light”) — plus open-source plugins tested in NovyDeck (Elgato CPU, BarRaider Stopwatch).

### Plugin actions in the block editor

The **Plugins** palette lists the actions of every installed plugin. Chain actions from **different plugins** in the same macro, with delays, conditions and any other block. The local assistant understands plugin names and never invents an action that is not installed.

![Macro chaining NovyDeck Clock and Google Assistant Command](docs/images/workshop-plugins.png)

### Start minimized

When NovyDeck starts with Windows, it can now stay minimized near the clock without showing its window (option under **Start NovyDeck when Windows starts**, in **Windows and shortcuts…**).

![Start minimized option](docs/images/start-minimized.png)

## Highlights

- **15 customizable LCD keys:** icons, colors, images, GIFs and short videos, with a preview matching the D6 display.
- **Profiles, pages and folders:** automatically switch profiles based on the foreground application.
- **Visual block editor:** build macros without scripts using shortcuts, text, applications, media, windows, conditions, loops and variables; simulate before running for real.
- **Local assistant:** turn a sentence in English or French into previewed blocks. Nothing is inserted without confirmation; optional local AI is off by default.
- **Stream Deck / OpenAction plugins:** import `.streamDeckPlugin` and `.sdPlugin` packages with isolated HTML settings ([compatibility, French](docs/PLUGINS-COMPATIBILITE.md)).
- **MCP server:** work with Claude, Codex or Cursor while approving every proposed change ([MCP guide, French](docs/MCP.md)).
- **Community plugin library:** browse and install plugins shared by the community from [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins). NovyDeck only connects after you agree, asks for confirmation and verifies each download's SHA-256; each plugin shows its security badges (Official, Scanned, Tested by NovyDeck).
- **Hardware report:** testing another deck brand? **Signaler un problème avec mon deck** (“Report a problem with my deck”) prepares an anonymized report (preview first) and opens a pre-filled GitHub issue; just add your deck model and what goes wrong.

## Compatibility

| Component | Status |
|---|---|
| Windows 10 and 11, 64-bit | Supported; per-user installer or portable ZIP |
| FIFINE AmpliGame D6 (15 keys) | Supported and tested; primary device |
| AJAZZ AKP153E rev. 2 (15 keys + side display) | Supported (experimental; dedicated 3×5 + right side display chassis) |
| Elgato Stream Deck | Tested |
| Other Mirabox-based decks (Mirabox, AJAZZ / Stream Dock…) | Expected to work; not tested yet |
| Stream Deck plugins | Unencrypted plugins supported; encrypted Elgato plugins not supported |
| Local AI (llama.cpp or Ollama) | Optional; disabled by default |
| macOS, Linux | Not supported |

NovyDeck is designed to work with any stream deck. So far it has been tested on the **FIFINE AmpliGame D6** and the **Elgato Stream Deck**. Since the D6 is built on Mirabox hardware, other brands based on the same Mirabox platform should also be compatible, but they have not been tested yet — reports are welcome: use **Signaler un problème avec mon deck** (“Report a problem with my deck”) in the app, or open an [issue](https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml).

Close FIFINE Control Deck before using the D6: it holds exclusive USB access to the device.

## Quick start / installation

1. Download the `NovyDeck-<version>-Setup.exe` asset from the [latest published release](https://github.com/HatiFlash/NovyDeck/releases/latest) and run it without administrator rights, or extract the matching `NovyDeck-<version>-Windows.zip`. Use the version actually listed on that page. A fresh installation uses `%LOCALAPPDATA%\Programs\NovyDeck`.
2. For updates, the installer updates an existing installation while preserving profiles, media and plugins. For a portable installation, close the app and replace the executables without deleting `config.json`, preferences, `assets` or `plugins`.
3. Launch NovyDeck from the Start menu (or the portable folder) and connect the D6. To explore without changing your profiles, choose **Profiles → ••• → Demo profile (15 keys)**. The same command resets the demo profile; you can also delete it like any other profile.
4. Drag an action from the library onto a key, or open the block editor.

## Gallery

| Dark theme (v0.19.5) | Light theme (v0.19.5) |
|---|---|
| ![NovyDeck 0.19.5 main interface, dark theme](docs/images/v0195-main-en.png) | ![NovyDeck 0.19.5 main interface, light theme](docs/images/v0195-main-light-en.png) |
| Main deck view in dark theme. | Main deck view in light theme. |

| Block workshop (v0.19.5) | Plugin store (v0.19.5) |
|---|---|
| ![NovyDeck 0.19.5 block workshop](docs/images/v0195-workshop-en.png) | ![NovyDeck 0.19.5 plugin store](docs/images/v0195-store-en.png) |
| Compose and edit automation blocks visually. | Browse and manage compatible plugins. |

| ON/OFF key (v0.19.5) | Local assistant (v0.19.5) |
|---|---|
| ![NovyDeck 0.19.5 ON/OFF key editor](docs/images/v0195-onoff-en.png) | ![NovyDeck 0.19.5 local assistant](docs/images/v0195-assistant-en.png) |
| Configure two-state keys with distinct icons and actions. | Preview a conditional macro proposed by local rules before adding it. |

| Media cropping | Rounded key corners |
|---|---|
| ![Crop preview for a D6 key](docs/images/novydeck-media-crop.png) | ![Before](docs/images/key-corners-before.png) ![After](docs/images/key-corners-after.png) |
| Preview on the key without changing the original file. | Backgrounds now follow the shape of each key. |

| Plugin settings: Elgato | Plugin settings: VolumeController |
|---|---|
| ![Elgato property inspector](docs/pi-product.png) | ![VolumeController property inspector](docs/pi-volume.png) |
| ![SignalRGB settings](docs/pi-signalrgb.png) | ![Elgato counter settings](docs/pi-counter.png) |

The plugin screenshots use UI test data, not installed user plugins.

## Features in detail

### Devices

The **FIFINE AmpliGame D6** is the primary controller, with 15 LCD keys, visual feedback, brightness control and automatic sleep. The **Elgato Stream Deck** has also been tested, using a direct HID driver with key synchronization and state feedback. Other Mirabox-based controllers (Mirabox, AJAZZ / Stream Dock…) share the D6's hardware platform and should work, but have not been tested yet.

### Visual block editor

Compose automations by dragging blocks in the interface, without AutoHotkey or scripts.

![NovyDeck block workflow](docs/workflow.png)

- **Audio:** adjust the foreground app or a specific executable without changing Windows master volume; switch between headset and speakers and immediately update the key icon and label.
- **Streaming and media:** control OBS Studio scenes, recording, streaming, replay buffer, sources and microphone; use Discord, the built-in soundboard and media controls.
- **Logic:** if/then/else blocks draw on 14 real-time conditions, including active window, playing audio, muted microphone, connected headset and global variables; a wait-until block is also available.
- **System and windows:** move or snap windows, bring them forward, simulate held keys with debounce and move the mouse relatively.
- **Plugin actions:** the **Plugins** palette lists the actions of every installed plugin; chain actions from different plugins in the same macro, mixed with any other block. Each plugin block keeps its own settings, and the local assistant understands plugin names (“add the stopwatch from NovyDeck Clock”) without ever inventing an action that is not installed.
- **Variables and triggers:** react to applications opening or closing, scheduled times or audio events; insert dynamic values such as `{heure}`, `{date}` and `{presse_papiers}` into messages and requests.

### Stream Deck and OpenAction plugins

Import `.streamDeckPlugin` and `.sdPlugin` packages from the built-in store, a file or a folder. In **Library → Plugins**, choose **Import this plugin** on a card, or use **Import all**.

![Plugin library card from a UI test](docs/plugins-store.png)

Native C++/Rust/C# executables, Node.js scripts (`@elgato/streamdeck` v2) and plugins with an HTML backend (`Runtime::Html`) are supported. HTML property inspectors run in an isolated WebView2 subprocess (`--isolated-inspector`) behind a restricted loopback proxy. Offline `sdpi-components` v3/v4 and BarRaider EasyPI are included, with dark-theme integration. Settings synchronize both ways (`setSettings`, `setGlobalSettings`) between the UI and hardware. Encrypted Elgato plugins are not supported.

### Plugin store and community library

Open **Library → Plugins** (**Bibliothèque → Plugins** in the French interface). The **Plugin store** button is first, above installed plugins. It opens a resizable window: after consenting to the GitHub connection, search or filter the community catalog, inspect descriptions and screenshots, then choose **Install** on the detail page. Installed plugins remain available in the tab below the button; local imports work offline.

1. **Installed in NovyDeck** (*Installés dans NovyDeck*): plugins already imported from a file, a folder or the built-in catalog. Drag one of their actions onto a key like any other action.
2. **Community** (*Communauté*): a public directory of plugins maintained in [HatiFlash/novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).

**Official NovyDeck plugins** (native, no Node.js required, also compatible with the Elgato software; source in [first-party/](https://github.com/HatiFlash/novydeck-plugins/tree/main/first-party)): **Clock** (clock, timer, stopwatch), **Counter** (counter, quick note, clipboard), **System Monitor** (CPU, RAM, GPU), **Now Playing** (title and cover of the current track), **OLED Saver** (black screen on the chosen monitor), **Home Assistant** (toggle entities, call services, show sensors) and **Google Assistant Command** (send a written command such as “turn on the living room light” to your Google Home devices, with your own Google Cloud project). Selected open-source plugins (Elgato CPU, BarRaider Stopwatch) are listed after being tested in NovyDeck.

How the community library works:

- NovyDeck stays offline until you click **Connect to the store**; it then downloads only the catalog (`registry.json`) from GitHub.
- Each card shows the name, version, author, license, tested decks and minimum NovyDeck version. Badges show whether a plugin is **Official**, **Scanned** automatically and **Tested by NovyDeck**; other community plugins are labelled **Community — unverified**.
- **Install…** opens a confirmation with the download address and the expected SHA-256. NovyDeck downloads the archive, checks its fingerprint and only then imports it. A matching fingerprint proves the file is the one listed, not that third-party code is safe: install only plugins you trust.

```mermaid
flowchart LR
  A[Plugin author] -->|pull request| B[novydeck-plugins registry]
  B -->|CI: schema, download, SHA-256, ZIP check| C[Maintainer review and merge]
  C --> D[registry.json]
  D -->|after your consent| E[NovyDeck: Library → Plugins → Community]
  E -->|confirm + SHA-256 verified| F[Plugin imported]
```

**Share your plugin:** publish a `.streamDeckPlugin` (or a `.zip` containing an `.sdPlugin` folder) at a stable HTTPS address, compute its SHA-256 (`certutil -hashfile file SHA256` on Windows), add an entry to `registry.json` following the [schema](https://github.com/HatiFlash/novydeck-plugins/blob/main/schema/registry.schema.json) and open a pull request. CI checks the entry automatically and the maintainer decides on publication. Full guide: [CONTRIBUTING.md](https://github.com/HatiFlash/novydeck-plugins/blob/main/CONTRIBUTING.md). The **Propose a plugin** button in the app opens the same page.

### Media and cropping

Crop images and videos non-destructively before sending them to a key: Fill or Fit/letterbox, 0.5×–3.0× zoom, repositioning and an immediate key preview. Windows Media Foundation decodes short videos without requiring FFmpeg; looping GIFs are supported. The gallery accepts PNG, JPEG, WebP and transparent SVG images as well as animations.

### Reliability and Elgato import

NovyDeck retains the last five healthy rotating backups (`backups/config-*.bak`) and offers guided restoration without overwriting good data with a corrupted file. Import a complete Elgato `.StreamDeckProfilesBackup` archive in one step, with automatic detection and conversion of its profiles. Macro simulation has no unsolicited system side effects.

### MCP integration

The built-in Model Context Protocol server connects to Claude Desktop, Claude Code, Codex CLI or Cursor from the AI toolbar. Assistants can inspect profiles and propose key layouts and macros; every proposed change is previewed and requires explicit approval before it is applied. No JSON configuration editing is required for the one-click connection.

### Interface and rendering

The interface uses hardware-accelerated wgpu rendering (DirectX 12 / Vulkan, with OpenGL fallback). Its key grid adapts to window size and display resolution. LCD keys can display images, looping GIFs and short videos. Profiles can be organized into folders and switched automatically when an application starts.

## Languages

The interface is available in **English** and **French**. NovyDeck follows the Windows language on first start; change it in **Settings → Language**. Each language is a single JSON file in [`res/i18n/`](res/i18n): to add yours, copy `en.json`, translate the values and open a pull request. See the [translation guide](docs/TRANSLATING.md).

## Privacy

NovyDeck works offline. Local AI stays on your PC and is optional and disabled by default; connected AI and network-enabled plugins are activated only with your explicit consent. Proposed assistant actions are previewed before insertion or application.

## Documentation

[Visual design (French)](docs/DESIGN.md) · [MCP and AI (French)](docs/MCP.md) · [Plugin architecture (French)](docs/PLUGINS-ARCHITECTURE.md) · [Plugin compatibility (French)](docs/PLUGINS-COMPATIBILITE.md) · [Elgato import (French)](docs/ELGATO.md) · [Device tests (French)](docs/TEST-PERIPHERIQUES.md) · [Media guide (French)](scripts/media/README.md)

## Earlier release history

- **0.15.0:** clearer deck header and Templates/Saved library labels; roomier key inspector; assistant conversations with structured, reviewable proposals and plugin clarification.
- **0.14.0:** direct block editing and drag-and-drop in the Workshop; clearer What's New cards and update progress; assistant proposals for installed plugin actions.
- **0.10.1:** cleaner deck header (texts inside the card, grouped page arrows greyed out on a single page); English fixes (Undo, library categories, step names, Add menu).
- **0.10.0:** redesigned interface with a new design system: graphite deck stage without neon glow, outline-free buttons, clearer key inspector with underlined tabs, cleaner action library, deeper colours in all themes and Semibold titles. Profiles, media and plugins are kept.
- **0.9.3:** security badges in the plugin store (automatic GitHub scan); official plugins 1.0.2 with logos and cleaner settings; no console during in-app updates; fixed secondary windows; ON/OFF state kept across pages.
- **0.9.2:** keys can alternate two user-selected ON/OFF images on short physical presses; English text and a fixed Windows and shortcuts dialog; official plugins 1.0.1 improve key text and CPU/RAM previews.
- **0.9.1:** the plugin store is now a fixed page of the app (no floating window), with a back button and Esc; plugin blocks in the block editor show readable plugin and action names; README presents the 0.9.0 features with screenshots.
- **0.9.0:** Play Store-style **plugin store** window (search, categories, detail page with screenshots, one-click install with SHA-256 check); seven official NovyDeck plugins plus tested open-source plugins; **plugin actions in the block editor**, combinable across plugins, understood by the local assistant; **start minimized** option when NovyDeck starts with Windows.
- **0.8.15:** English interface with a language selector (**Settings → Language**) and community translations as simple JSON files; optional update check at startup (asked once); release notes shown before installing an update and a **What's new** window after it.
- **0.8.14:** update from the app: **À propos → Vérifier les mises à jour** (About → Check for updates) checks the latest GitHub release; **Télécharger et installer** (Download and install) verifies the installer's SHA-256, closes NovyDeck, installs over it (profiles, media and plugins kept) and restarts it. Portable copies are pointed to the download page.
- **0.8.13:** the **Basculer l'audio** (audio switch) action can be dropped onto a key before choosing its two devices, which are then set in the inspector; previously it was rejected with “Choisis deux périphériques audio différents”.
- **0.8.12:** community plugin library (**Bibliothèque → Plugins → Communauté**), anonymized hardware report with a pre-filled GitHub issue, and the **Crop** button under the key preview is no longer cut off.
- **0.8.11:** NOVYDECK lettering on the deck chassis, with UI test coverage and updated captures and video.
- **0.8.10:** preserve the user's transparent logo across PNGs and Windows icon sizes; add reproducible resource generation and an alpha-channel regression test.

See [GitHub Releases](https://github.com/HatiFlash/NovyDeck/releases) for full release notes.

## Build from source

NovyDeck is written in Rust. Build and test with locked dependencies; building the Windows installer requires Inno Setup 6 or 7.

```bash
git clone https://github.com/HatiFlash/NovyDeck.git
cd NovyDeck
cargo build --release --locked
cargo test --locked
powershell -ExecutionPolicy Bypass -File tools\Build-Installer.ps1 -Version 0.21.0 -Build
```

## License & credits

NovyDeck is distributed under the [MIT license](LICENSE). The source repository does not include proprietary third-party binaries, protected archives or closed resource packs. Interface icons come from [IconPark](https://github.com/bytedance/IconPark) (ByteDance), licensed under Apache 2.0; only the icons in use are bundled and recolored for NovyDeck ([notice](res/iconpark/NOTICE.md), [license](res/iconpark/LICENSE)). See [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) for notices covering open-source dependencies and bundled libraries.
