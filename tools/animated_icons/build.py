"""Génère res/animated-icons et res/animated-icons-ios (images, GIF et catalogue).

    pip install resvg-py svgelements pillow
    python tools/animated_icons/build.py [lot/icône …]

`audio/switch-audio` garde son morphing d'origine : seul `smooth_switch.py` en retouche l'échelle.
"""
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import added  # noqa: E402
import existing  # noqa: E402
import existing2  # noqa: E402,F401
import lights  # noqa: E402,F401
import volumes  # noqa: E402,F401
from engine import DELAY, encode, frames, render, resolve  # noqa: E402

RES = Path(__file__).resolve().parents[2] / 'res'
ROOTS = {False: RES / 'animated-icons', True: RES / 'animated-icons-ios'}
from labels import ADDED_ANIMS, LOT, label, state  # noqa: E402


def transitions():
    """{icône: [(animation, état de départ, état d'arrivée)]}"""
    catalog = json.loads((ROOTS[False] / 'catalog.json').read_text(encoding='utf-8'))
    known = {f"{lot['id']}/{icon['id']}": [(a['id'], a['from'], a['to']) for a in icon['animations']]
             for lot in catalog['lots'] for icon in lot['icons']}
    known.update(ADDED_ANIMS)
    return catalog, known


def make(job):
    key, moves = job
    draw, states, anims = existing.ICONS[key]
    counts = {}
    for ios, root in ROOTS.items():
        folder = root / key
        folder.mkdir(parents=True, exist_ok=True)
        rest = {name: render(draw, resolve(s, s, 1, None, None), ios) for name, s in states.items()}
        for name, face in rest.items():
            face.save(folder / f'rest-{name}.png', optimize=True)
        for anim, a, b in moves:
            images = frames(draw, states[a], states[b], anims[anim], anim, ios)
            # Les deux extrémités sont exactement les faces de repos.
            assert images[0].tobytes() == rest[a].tobytes(), (key, anim, 'début')
            assert images[-1].tobytes() == rest[b].tobytes(), (key, anim, 'fin')
            if not ios:
                lit = [sum(v > 32 for v in im.convert('L').tobytes()) for im in images]
                assert min(lit) > .25 * min(lit[0], lit[-1]), (key, anim, 'image presque vide', lit)
            encode(images, folder / f'{anim}.gif')
            counts[anim] = len(images)
    return key, counts


def main():
    catalog, moves = transitions()
    wanted = sys.argv[1:] or [k for k in existing.ICONS]
    with ProcessPoolExecutor() as pool:
        counts = dict(pool.map(make, [(k, moves[k]) for k in wanted]))
    lots = {lot['id']: lot for lot in catalog['lots']}
    for key in wanted:
        lot, name = key.split('/')
        if lot not in lots:
            lots[lot] = {'id': lot, 'label_fr': LOT[lot][0], 'label_en': LOT[lot][1], 'icons': []}
            catalog['lots'].append(lots[lot])
        entry = next((i for i in lots[lot]['icons'] if i['id'] == name), None)
        if entry is None:
            entry = {'id': name}
            lots[lot]['icons'].append(entry)
        states = list(dict.fromkeys([*(s['id'] for s in entry.get('states', [])), *existing.ICONS[key][1]]))
        fr, en, words_fr, words_en = label(key, entry, added.LABELS.get(key))
        entry.update(label_fr=fr, label_en=en, states=[
            {'id': s, 'file': f'{key}/rest-{s}.png', 'fr': state(key, s)[0], 'en': state(key, s)[1]}
            for s in states], animations=[
            {'id': a, 'from': x, 'to': y, 'file': f'{key}/{a}.gif', 'duration_ms': counts[key][a] * DELAY,
             'frames': counts[key][a]} for a, x, y in moves[key]], keywords_fr=words_fr, keywords_en=words_en)
    text = json.dumps(catalog, ensure_ascii=False, indent=2) + '\n'
    for root in ROOTS.values():
        (root / 'catalog.json').write_text(text, encoding='utf-8', newline='\n')
    print(len(wanted), 'icônes,', sum(len(c) for c in counts.values()), 'animations par style')


if __name__ == '__main__':
    main()
