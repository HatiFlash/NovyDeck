#!/usr/bin/env python3
"""Build the built-in 'NovyDeck Essentials' icon pack from Tabler Icons (MIT).

Generates 144x144 pre-rendered PNG icons (white glyph ~60% centered on solid #000000
background, optimized 4-bit 16-level grayscale palette) plus catalog.json, LICENSE,
and NOTICE.txt under res/icon-packs/novydeck-essentials/.

All brand/trademark icons are excluded.

Usage:
    python3 tools/build-icon-pack.py --source /path/to/@tabler/icons

Requires Pillow (PIL) and either:
  - Node.js with @resvg/resvg-js (fastest, batched), or
  - cairosvg / resvg CLI / rsvg-convert.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

PACK_ID = "novydeck-essentials"
PACK_NAME = "NovyDeck Essentials"
CANVAS_SIZE = 144
GLYPH_SIZE = 86  # ~60% of 144px
GLYPH_OFFSET = (CANVAS_SIZE - GLYPH_SIZE) // 2

# Exclude Brand category and any trademarked / proprietary icon names.
EXCLUDED_CATEGORIES = {"Brand"}
EXCLUDED_PREFIXES = ("brand-",)
EXCLUDED_SUBSTRINGS = (
    "elgato",
    "fifine",
    "streamdeck",
    "stream-deck",
    "playstation",
    "xbox",
    "nintendo",
    "apple",
    "windows",
    "android",
    "linux",
    "macos",
    "discord",
    "twitch",
    "youtube",
    "spotify",
    "steam",
    "facebook",
    "instagram",
    "twitter",
    "tiktok",
    "github",
    "gitlab",
    "google",
    "microsoft",
    "amazon",
    "netflix",
    "paypal",
    "visa",
    "mastercard",
    "bitcoin",
    "ethereum",
    "whatsapp",
    "telegram",
    "slack",
    "zoom",
)
# Non-trademark generic words that contain an excluded substring (e.g. zoom-in, window).
ALLOWED_GENERIC = {
    "zoom-in",
    "zoom-out",
    "zoom-cancel",
    "zoom-check",
    "zoom-code",
    "zoom-exclamation",
    "zoom-filled",
    "zoom-in-area",
    "zoom-in-area-filled",
    "zoom-in-filled",
    "zoom-money",
    "zoom-out-area",
    "zoom-out-filled",
    "zoom-pan",
    "zoom-question",
    "zoom-replace",
    "zoom-reset",
    "zoom-scan",
    "zoom",
    "pineapple",
    "apple",
    "apple-filled",
    "steam",
}

CATEGORY_FR: dict[str, str] = {
    "Animals": "Animaux",
    "Arrows": "Flèches",
    "Badges": "Badges",
    "Buildings": "Bâtiments",
    "Charts": "Graphiques",
    "Communication": "Communication",
    "Computers": "Informatique",
    "Currencies": "Devises",
    "Database": "Base de données",
    "Design": "Design",
    "Development": "Développement",
    "Devices": "Appareils",
    "Document": "Documents",
    "E-commerce": "Commerce",
    "Electrical": "Électricité",
    "Extensions": "Extensions",
    "Food": "Alimentation",
    "Games": "Jeux",
    "Gender": "Genre",
    "Gestures": "Gestes",
    "Health": "Santé",
    "Laundry": "Entretien",
    "Letters": "Lettres",
    "Logic": "Logique",
    "Map": "Carte et lieux",
    "Math": "Mathématiques",
    "Media": "Média",
    "Mood": "Humeur",
    "Nature": "Nature",
    "Numbers": "Nombres",
    "Photography": "Photo",
    "Shapes": "Formes",
    "Sport": "Sport",
    "Symbols": "Symboles",
    "System": "Système",
    "Text": "Texte",
    "Vehicles": "Véhicules",
    "Version control": "Versions",
    "Weather": "Météo",
    "Zodiac": "Zodiaque",
}

# Common EN -> FR keyword map to improve French search across the pack.
TOKEN_FR: dict[str, str] = {
    "add": "ajouter",
    "adjustments": "réglages",
    "alarm": "alarme",
    "alert": "alerte",
    "align": "aligner",
    "anchor": "ancre",
    "apps": "applications",
    "archive": "archive",
    "arrow": "flèche",
    "arrows": "flèches",
    "audio": "audio son",
    "award": "récompense",
    "back": "retour",
    "backspace": "effacer",
    "badge": "badge",
    "bag": "sac",
    "ban": "interdire",
    "battery": "batterie",
    "bell": "cloche notification",
    "bluetooth": "bluetooth",
    "bolt": "éclair",
    "book": "livre",
    "bookmark": "favori signet",
    "box": "boîte",
    "brightness": "luminosité",
    "broadcast": "diffusion",
    "browser": "navigateur",
    "brush": "pinceau",
    "bug": "bogue",
    "building": "bâtiment",
    "bulb": "ampoule lumière",
    "calculator": "calculatrice",
    "calendar": "calendrier",
    "call": "appel",
    "camera": "caméra appareil photo",
    "cancel": "annuler",
    "car": "voiture",
    "card": "carte",
    "cart": "panier",
    "cast": "diffuser",
    "category": "catégorie",
    "chart": "graphique",
    "chat": "discussion",
    "check": "valider cocher",
    "checkbox": "case",
    "chevron": "chevron flèche",
    "circle": "cercle",
    "clipboard": "presse-papiers",
    "clock": "horloge heure",
    "close": "fermer",
    "cloud": "nuage cloud",
    "code": "code",
    "coffee": "café",
    "coin": "pièce",
    "color": "couleur",
    "columns": "colonnes",
    "command": "commande",
    "compass": "boussole",
    "copy": "copier",
    "cpu": "processeur",
    "credit": "crédit",
    "crop": "rogner",
    "cross": "croix",
    "crown": "couronne",
    "cube": "cube",
    "cursor": "curseur",
    "cut": "couper",
    "dashboard": "tableau de bord",
    "database": "base de données",
    "delete": "supprimer",
    "desktop": "bureau écran",
    "device": "appareil",
    "dial": "molette",
    "dice": "dé",
    "disc": "disque",
    "display": "affichage écran",
    "door": "porte",
    "dots": "points menu",
    "down": "bas",
    "download": "télécharger",
    "drop": "goutte",
    "ear": "oreille",
    "edit": "modifier éditer",
    "eject": "éjecter",
    "equalizer": "égaliseur",
    "eraser": "gomme",
    "error": "erreur",
    "exclamation": "alerte",
    "export": "exporter",
    "eye": "œil voir",
    "fast": "rapide",
    "favorite": "favori",
    "file": "fichier",
    "files": "fichiers",
    "film": "film vidéo",
    "filter": "filtre",
    "fingerprint": "empreinte",
    "fire": "feu",
    "flag": "drapeau",
    "flame": "flamme",
    "flash": "flash",
    "folder": "dossier",
    "font": "police",
    "forward": "avance suivant",
    "frame": "cadre",
    "fullscreen": "plein écran",
    "game": "jeu",
    "gamepad": "manette",
    "gauge": "jauge",
    "gear": "engrenage paramètres",
    "gift": "cadeau",
    "git": "git",
    "globe": "globe monde",
    "graph": "graphique",
    "grid": "grille",
    "group": "groupe",
    "hand": "main",
    "hash": "dièse",
    "headphones": "casque audio",
    "headset": "casque micro",
    "heart": "cœur",
    "help": "aide",
    "hide": "masquer",
    "history": "historique",
    "home": "maison accueil",
    "hourglass": "sablier",
    "house": "maison",
    "image": "image",
    "import": "importer",
    "inbox": "boîte de réception",
    "info": "info",
    "input": "entrée",
    "key": "clé touche",
    "keyboard": "clavier",
    "lamp": "lampe",
    "language": "langue",
    "laptop": "ordinateur portable",
    "layers": "calques",
    "layout": "disposition",
    "leaf": "feuille",
    "left": "gauche",
    "library": "bibliothèque",
    "light": "lumière",
    "lightning": "éclair",
    "link": "lien",
    "list": "liste",
    "live": "direct",
    "loader": "chargement",
    "location": "position lieu",
    "lock": "verrouiller cadenas",
    "login": "connexion",
    "logout": "déconnexion",
    "loop": "boucle",
    "magic": "magie",
    "mail": "courriel mail",
    "map": "carte",
    "maximize": "agrandir",
    "media": "média",
    "menu": "menu",
    "message": "message",
    "mic": "micro microphone",
    "microphone": "micro microphone",
    "minimize": "réduire",
    "minus": "moins retirer",
    "mobile": "mobile téléphone",
    "monitor": "écran moniteur",
    "mood": "humeur",
    "moon": "lune nuit",
    "mouse": "souris",
    "move": "déplacer",
    "movie": "film",
    "music": "musique",
    "mute": "muet silence",
    "network": "réseau",
    "new": "nouveau",
    "next": "suivant",
    "night": "nuit",
    "note": "note",
    "notes": "notes",
    "notification": "notification",
    "number": "nombre",
    "off": "éteint désactivé",
    "on": "allumé activé",
    "open": "ouvrir",
    "output": "sortie",
    "package": "paquet",
    "page": "page",
    "paint": "peinture",
    "palette": "palette",
    "paper": "papier",
    "pause": "pause",
    "pen": "stylo",
    "pencil": "crayon",
    "percent": "pourcent",
    "phone": "téléphone",
    "photo": "photo",
    "picture": "image",
    "pin": "épingle",
    "plane": "avion",
    "play": "lecture jouer",
    "player": "lecteur",
    "playlist": "liste de lecture",
    "plug": "prise brancher",
    "plus": "plus ajouter",
    "podcast": "podcast",
    "point": "point",
    "power": "alimentation allumer éteindre",
    "prev": "précédent",
    "previous": "précédent",
    "print": "imprimer",
    "printer": "imprimante",
    "profile": "profil",
    "puzzle": "puzzle extension",
    "qr": "qr",
    "question": "question",
    "radio": "radio",
    "rain": "pluie",
    "record": "enregistrer",
    "redo": "rétablir",
    "refresh": "actualiser",
    "reload": "recharger",
    "remove": "retirer",
    "repeat": "répéter",
    "reply": "répondre",
    "report": "rapport",
    "reset": "réinitialiser",
    "resize": "redimensionner",
    "rewind": "retour arrière",
    "right": "droite",
    "robot": "robot",
    "rocket": "fusée",
    "rotate": "pivoter",
    "router": "routeur",
    "rss": "flux",
    "ruler": "règle",
    "run": "exécuter",
    "save": "enregistrer sauvegarder",
    "scan": "scanner",
    "scissors": "ciseaux couper",
    "screen": "écran",
    "screenshot": "capture",
    "search": "rechercher",
    "security": "sécurité",
    "select": "sélectionner",
    "send": "envoyer",
    "server": "serveur",
    "settings": "paramètres réglages",
    "share": "partager",
    "shield": "bouclier sécurité",
    "shop": "boutique",
    "shopping": "achats",
    "shuffle": "aléatoire",
    "signal": "signal",
    "skip": "passer",
    "sleep": "veille",
    "sliders": "curseurs",
    "smart": "connecté",
    "smile": "sourire",
    "snow": "neige",
    "sort": "trier",
    "sound": "son audio",
    "sparkle": "étincelle",
    "speaker": "haut-parleur enceinte",
    "speed": "vitesse",
    "square": "carré",
    "star": "étoile",
    "start": "démarrer",
    "stats": "statistiques",
    "status": "état",
    "stop": "arrêt stopper",
    "stopwatch": "chronomètre",
    "store": "magasin",
    "stream": "flux stream",
    "sun": "soleil jour",
    "switch": "basculer interrupteur",
    "sync": "synchroniser",
    "system": "système",
    "table": "tableau",
    "tablet": "tablette",
    "tag": "étiquette",
    "target": "cible",
    "temperature": "température",
    "terminal": "terminal console",
    "text": "texte",
    "thermometer": "thermomètre",
    "thumb": "pouce",
    "ticket": "billet",
    "time": "temps heure",
    "timer": "minuteur",
    "toggle": "bascule interrupteur",
    "tool": "outil",
    "tools": "outils",
    "trash": "corbeille supprimer",
    "tree": "arbre",
    "trending": "tendance",
    "triangle": "triangle",
    "trophy": "trophée",
    "truck": "camion",
    "tv": "télé",
    "undo": "annuler",
    "unlink": "délier",
    "unlock": "déverrouiller",
    "up": "haut",
    "update": "mise à jour",
    "upload": "envoyer téléverser",
    "usb": "usb",
    "user": "utilisateur",
    "users": "utilisateurs",
    "video": "vidéo",
    "view": "vue",
    "voice": "voix",
    "volume": "volume son",
    "wallet": "portefeuille",
    "wand": "baguette",
    "warning": "avertissement",
    "watch": "montre",
    "water": "eau",
    "wave": "onde",
    "weather": "météo",
    "webcam": "webcam caméra",
    "wifi": "wifi réseau",
    "wind": "vent",
    "window": "fenêtre",
    "world": "monde",
    "wrench": "clé outil",
    "write": "écrire",
    "x": "fermer croix",
    "zoom": "zoom",
}

# 16-level grayscale palette (indices 0..15 => RGB 0, 17, 34, ..., 255)
PALETTE_16 = []
for _i in range(16):
    _v = _i * 17
    PALETTE_16.extend([_v, _v, _v])
PALETTE_16.extend([0] * (768 - len(PALETTE_16)))


def is_excluded(slug: str, category: str) -> bool:
    if category in EXCLUDED_CATEGORIES:
        return True
    if any(slug.startswith(prefix) for prefix in EXCLUDED_PREFIXES):
        return True
    if slug in ALLOWED_GENERIC:
        return False
    for sub in EXCLUDED_SUBSTRINGS:
        if sub in slug:
            return True
    return False


def slugify_category(cat: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", cat.lower()).strip("-") or "misc"


def humanize_name(slug: str) -> str:
    return " ".join(part.capitalize() for part in slug.split("-") if part)


def fr_keywords(slug: str, tags: list[str], cat_fr: str) -> list[str]:
    words: list[str] = []
    seen: set[str] = set()

    def add(w: str) -> None:
        for token in w.lower().split():
            if token and token not in seen:
                seen.add(token)
                words.append(token)

    add(cat_fr)
    for part in slug.split("-"):
        mapped = TOKEN_FR.get(part.lower())
        if mapped:
            add(mapped)
    for tag in tags:
        for part in re.split(r"[^a-zA-Z0-9]+", tag):
            mapped = TOKEN_FR.get(part.lower())
            if mapped:
                add(mapped)
    return words


def recolor_svg_white(svg_text: str) -> str:
    # Replace currentColor with pure white #ffffff so strokes/fills render white.
    text = svg_text.replace("currentColor", "#ffffff")
    text = text.replace("stroke=\"#000000\"", "stroke=\"#ffffff\"")
    text = text.replace("stroke=\"#000\"", "stroke=\"#ffffff\"")
    text = text.replace("fill=\"#000000\"", "fill=\"#ffffff\"")
    text = text.replace("fill=\"#000\"", "fill=\"#ffffff\"")
    return text


def optimize_png_from_rgba(rgba_path: Path, out_path: Path) -> None:
    """Composite white glyph RGBA onto 144x144 #000000 and save as 4-bit palette PNG."""
    with Image.open(rgba_path) as glyph:
        glyph = glyph.convert("RGBA")
        if glyph.size != (GLYPH_SIZE, GLYPH_SIZE):
            glyph = glyph.resize((GLYPH_SIZE, GLYPH_SIZE), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (CANVAS_SIZE, CANVAS_SIZE), (0, 0, 0, 255))
        canvas.alpha_composite(glyph, (GLYPH_OFFSET, GLYPH_OFFSET))
        gray = canvas.convert("L")
        # Quantize 0..255 to 16 grayscale levels (0..15) for crisp anti-aliased white-on-black
        # while keeping each 144x144 PNG ~700-1500 bytes.
        indexed = gray.point(lambda p: (p + 8) // 17, mode="P")
        indexed.putpalette(PALETTE_16)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        indexed.save(out_path, format="PNG", optimize=True, bits=4)


def _optimize_worker(pair: tuple[str, str]) -> None:
    optimize_png_from_rgba(Path(pair[0]), Path(pair[1]))


def render_with_node_resvg(jobs: list[tuple[Path, Path]], node_modules_dir: Path) -> bool:
    """Render all SVGs in one Node.js process using @resvg/resvg-js."""
    node_bin = shutil.which("node")
    if not node_bin:
        return False
    resvg_pkg = node_modules_dir / "@resvg" / "resvg-js"
    if not resvg_pkg.exists():
        return False

    js_code = r"""
const fs = require('fs');
const path = require('path');
const { Resvg } = require(process.argv[2]);
const manifest = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
const glyphSize = parseInt(process.argv[4], 10);
for (const item of manifest) {
  let svg = fs.readFileSync(item.svg, 'utf8');
  svg = svg.replaceAll('currentColor', '#ffffff')
           .replaceAll('stroke="#000000"', 'stroke="#ffffff"')
           .replaceAll('stroke="#000"', 'stroke="#ffffff"')
           .replaceAll('fill="#000000"', 'fill="#ffffff"')
           .replaceAll('fill="#000"', 'fill="#ffffff"');
  const resvg = new Resvg(svg, {
    fitTo: { mode: 'width', value: glyphSize },
    background: 'rgba(0, 0, 0, 0)',
  });
  const pngData = resvg.render().asPng();
  fs.mkdirSync(path.dirname(item.rgba), { recursive: true });
  fs.writeFileSync(item.rgba, pngData);
}
"""
    with tempfile.TemporaryDirectory(prefix="novydeck-icons-") as tmp:
        tmp_path = Path(tmp)
        script_path = tmp_path / "render.cjs"
        manifest_path = tmp_path / "manifest.json"
        script_path.write_text(js_code, encoding="utf-8")

        rgba_jobs = []
        opt_jobs = []
        for idx, (svg_path, out_path) in enumerate(jobs):
            rgba_path = tmp_path / "rgba" / f"{idx}.png"
            rgba_jobs.append({"svg": str(svg_path), "rgba": str(rgba_path)})
            opt_jobs.append((str(rgba_path), str(out_path)))

        manifest_path.write_text(json.dumps(rgba_jobs), encoding="utf-8")
        subprocess.run(
            [node_bin, str(script_path), str(resvg_pkg), str(manifest_path), str(GLYPH_SIZE)],
            check=True,
        )
        workers = max(1, min(os.cpu_count() or 4, 8))
        with concurrent.futures.ProcessPoolExecutor(max_workers=workers) as pool:
            list(pool.map(_optimize_worker, opt_jobs, chunksize=64))
    return True


def render_with_cairosvg(jobs: list[tuple[Path, Path]]) -> bool:
    try:
        import cairosvg  # type: ignore
    except ImportError:
        return False

    with tempfile.TemporaryDirectory(prefix="novydeck-icons-") as tmp:
        tmp_path = Path(tmp)
        for idx, (svg_path, out_path) in enumerate(jobs):
            svg = recolor_svg_white(svg_path.read_text(encoding="utf-8"))
            rgba_path = tmp_path / f"{idx}.png"
            cairosvg.svg2png(
                bytestring=svg.encode("utf-8"),
                write_to=str(rgba_path),
                output_width=GLYPH_SIZE,
                output_height=GLYPH_SIZE,
            )
            optimize_png_from_rgba(rgba_path, out_path)
    return True


def build_pack(source_dir: Path, output_dir: Path, include_filled: bool = False) -> None:
    icons_meta_path = source_dir / "icons.json"
    pkg_json_path = source_dir / "package.json"
    license_path = source_dir / "LICENSE"
    outline_dir = source_dir / "icons" / "outline"
    filled_dir = source_dir / "icons" / "filled"

    if not icons_meta_path.is_file() or not outline_dir.is_dir():
        raise SystemExit(f"Invalid @tabler/icons directory: {source_dir}")

    pkg = json.loads(pkg_json_path.read_text(encoding="utf-8"))
    tabler_version = pkg.get("version", "unknown")
    icons_meta = json.loads(icons_meta_path.read_text(encoding="utf-8"))

    if output_dir.exists():
        shutil.rmtree(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)

    jobs: list[tuple[Path, Path]] = []
    catalog_icons: list[dict[str, object]] = []
    categories_seen: dict[str, tuple[str, str]] = {}

    for slug in sorted(icons_meta.keys()):
        meta = icons_meta[slug]
        category_en = meta.get("category") or "General"
        if is_excluded(slug, category_en):
            continue
        styles = meta.get("styles", {})
        tags = [str(t) for t in meta.get("tags", []) if isinstance(t, (str, int, float))]
        cat_slug = slugify_category(category_en)
        cat_fr = CATEGORY_FR.get(category_en, category_en)
        categories_seen[cat_slug] = (category_en, cat_fr)

        style_list = []
        if "outline" in styles and (outline_dir / f"{slug}.svg").is_file():
            style_list.append(("outline", outline_dir / f"{slug}.svg", slug, ""))
        if include_filled and "filled" in styles and (filled_dir / f"{slug}.svg").is_file():
            style_list.append(("filled", filled_dir / f"{slug}.svg", f"{slug}-filled", " (Filled)"))

        for _style, svg_path, icon_id, suffix in style_list:
            rel_file = f"icons/{cat_slug}/{icon_id}.png"
            out_path = output_dir / rel_file
            jobs.append((svg_path, out_path))
            name_en = humanize_name(slug) + suffix
            kw_en = sorted({t.lower() for t in tags} | {p.lower() for p in slug.split("-") if p})
            kw_fr = fr_keywords(slug, tags, cat_fr)
            entry = {
                "id": icon_id,
                "file": rel_file,
                "cat": cat_slug,
                "name": name_en,
                "kw_en": " ".join(kw_en),
                "kw_fr": " ".join(kw_fr),
            }
            catalog_icons.append(entry)

    node_modules = source_dir.parent.parent
    rendered = render_with_node_resvg(jobs, node_modules)
    if not rendered:
        rendered = render_with_cairosvg(jobs)
    if not rendered:
        raise SystemExit(
            "No SVG renderer available. Install @resvg/resvg-js (Node) or cairosvg (Python)."
        )

    categories = [
        {"id": cid, "en": en, "fr": fr}
        for cid, (en, fr) in sorted(categories_seen.items())
    ]
    catalog = {
        "schema_version": 1,
        "id": PACK_ID,
        "name": PACK_NAME,
        "source": f"Tabler Icons {tabler_version}",
        "license": "MIT",
        "icon_size": CANVAS_SIZE,
        "categories": categories,
        "icons": catalog_icons,
    }
    (output_dir / "catalog.json").write_text(
        json.dumps(catalog, ensure_ascii=False, separators=(",", ":")),
        encoding="utf-8",
    )
    if license_path.is_file():
        shutil.copyfile(license_path, output_dir / "LICENSE")

    notice = (
        f"NovyDeck Essentials — Built-in Icon Pack\n"
        f"Source: Tabler Icons v{tabler_version} (https://tabler.io/icons)\n"
        f"License: MIT License (see LICENSE in this directory)\n"
        f"Copyright (c) 2020-2026 Paweł Kuna\n"
        f"\n"
        f"Icons included: {len(catalog_icons)} PNG icons ({CANVAS_SIZE}x{CANVAS_SIZE}, white glyph on #000000 background).\n"
        f"All brand/trademark icons are excluded.\n"
        f"Regenerate with: python3 tools/build-icon-pack.py --source <path-to-@tabler/icons>\n"
    )
    (output_dir / "NOTICE.txt").write_text(notice, encoding="utf-8")

    total_bytes = sum(p.stat().st_size for p in output_dir.rglob("*") if p.is_file())
    print(
        f"Built {PACK_NAME}: {len(catalog_icons)} icons across {len(categories)} categories, "
        f"{total_bytes / (1024 * 1024):.2f} MiB total in {output_dir}"
    )


def main() -> None:
    repo_root = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description="Build NovyDeck Essentials icon pack")
    parser.add_argument(
        "--source",
        type=Path,
        required=True,
        help="Path to @tabler/icons package directory (containing icons.json and icons/outline/)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=repo_root / "res" / "icon-packs" / PACK_ID,
        help="Output directory for the built icon pack",
    )
    parser.add_argument(
        "--include-filled",
        action="store_true",
        help="Also include filled icon variants",
    )
    args = parser.parse_args()
    build_pack(args.source, args.output, include_filled=args.include_filled)


if __name__ == "__main__":
    main()
