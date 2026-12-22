"""Libellés du catalogue : ceux de l'état (français, anglais), de l'icône et ses mots-clés."""

LOT = {'daily': ('Quotidien', 'Everyday')}

STATES = {k: tuple(v.split('|')) for k, v in (line.split('=', 1) for line in '''
off=éteint|off
on=allumé|on
forte=forte conso|high usage
ferme=fermé|closed
fermee=fermée|closed
mi=à moitié|half open
ouvert=ouvert|open
ouverte=ouverte|open
verrouille=verrouillé|locked
deverrouille=déverrouillé|unlocked
repos19=19°, au repos|19°, idle
repos22=22°, au repos|22°, idle
chauffe21=21°, en chauffe|21°, heating
froid=froid|cold
chaud=chaud|hot
vit1=vitesse 1|speed 1
vit3=vitesse 3|speed 3
absent=absent|away
present=présent|present
desarmee=désarmée|disarmed
armee=armée|armed
declenchee=déclenchée|triggered
base=à la base|docked
en-cours=en cours|running
live=en direct|live
prive=privé|private
t21=21°|21°
t29=29°|29°
h45=45 %|45%
h70=70 %|70%
repos=repos|rest
lecture=lecture|playing
pause=pause|paused
actif=actif|active
inactif=inactif|inactive
haut-parleur=haut-parleur|speaker
casque=casque|headphones
muet=muet|muted
sourdine=sourdine|deafened
hors-vocal=hors vocal|disconnected
en-vocal=en vocal|connected
arret=arrêté|stopped
enregistrement=enregistrement|recording
hors-ligne=hors ligne|offline
en-direct=en direct|live
scene-1=scène 1|scene 1
scene-2=scène 2|scene 2
scene-3=scène 3|scene 3
visible=visible|visible
masquee=masquée|hidden
arretee=arrêtée|stopped
active=active|active
eveille=éveillé|awake
veille=en veille|asleep
basse=basse|low
haute=haute|high
sombre=sombre|dark
clair=clair|light
connecte=connecté|connected
faible=faible|low
deconnecte=déconnecté|disconnected
normale=normale|normal
charge=en charge|charging
focus=concentration|focus
actives=activées|on
npd=ne pas déranger|do not disturb
bureau1=bureau 1|desktop 1
bureau2=bureau 2|desktop 2
bureau3=bureau 3|desktop 3
ecran1=écran 1|display 1
ecran2=écran 2|display 2
deconnectee=déconnectée|disconnected
connectee=connectée|connected
batterie-faible=batterie faible|low battery
pret=prêt|ready
lance=lancé|running
f60=60 FPS|60 FPS
f144=144 FPS|144 FPS
f24=24 FPS|24 FPS
bon=bon|good
moyen=moyen|fair
mauvais=mauvais|bad
enregistre=enregistré|recorded
debloque=débloqué|unlocked
en-ligne=en ligne|online
dnd=ne pas déranger|do not disturb
parle=parle|talking
p1=profil 1|profile 1
p2=profil 2|profile 2
p3=profil 3|profile 3
libre=libre|free
partie=partie|playing
victoire=victoire|victory
terminee=terminée|finished
entrant=appel entrant|incoming
en-appel=en appel|in call
baissee=baissée|lowered
levee=levée|raised
lu=lu|read
nouveau=nouveau|new
envoye=envoyé|sent
aucun=aucun|none
trois=trois|three
douze=douze|twelve
notif=notification|notification
silence=silence|silenced
agenda=agenda|agenda
imminent=imminent|due soon
disponible=disponible|available
occupe=occupé|busy
neutre=neutre|neutral
succes=succès|success
echec=échec|failure
avant=avant|before
commit=validé|committed
local=local|local
pousse=envoyé|pushed
tire=récupéré|pulled
reussi=réussi|succeeded
echoue=échoué|failed
arrete=arrêté|stopped
demarre=démarré|running
erreur=erreur|error
deploye=déployé|deployed
pose=posé|set
atteint=atteint|hit
execution=en exécution|running
vide=vide|empty
code=avec code|with code
un=un|one
annuler=annuler|undo
retablir=rétablir|redo
attente=en attente|waiting
termine=terminé|done
exporte=exporté|exported
choisie=choisie|picked
regle=règle|ruler
grille=grille|grid
debut=début|start
milieu=milieu|middle
marque=marqué|marked
modifie=modifié|modified
headphones=casque|headphones
speakers=enceintes|speakers
hdmi=HDMI|HDMI
bluetooth=Bluetooth|Bluetooth
soundbar=barre de son|soundbar
selectionne=sélectionné|selected
usb-studio=micro USB / studio|USB / studio mic
indisponible=indisponible|unavailable
0=0 %|0%
25=25 %|25%
50=50 %|50%
75=75 %|75%
100=100 %|100%
eteinte=éteinte|off
chaud-25=blanc chaud, 25 %|warm white, 25%
chaud-30=blanc chaud, 30 %|warm white, 30%
chaud-60=blanc chaud, 60 %|warm white, 60%
chaud-80=blanc chaud, 80 %|warm white, 80%
chaud-100=blanc chaud, 100 %|warm white, 100%
bleu-60=bleu, 60 %|blue, 60%
injoignable=injoignable|unreachable
lavage=lavage|washing
sonne=sonne|ringing
garee=garée|parked
tout=tout|all
joue=en lecture|playing
fini=terminé|finished
a-jour=à jour|up to date
coupe=coupé|off
protege=protégé|protected
1=1|1
5=5|5
6=6|6
pleine=pleine|full
plein=plein|full
invisible=invisible|invisible
sourire=sourire|smile
triste=triste|sad
corrige=corrigé|fixed
aime=aimé|liked
eteint=éteint|out
allume=allumé|burning
court=en cours|running
'''.strip().splitlines())}

# Quelques états n'ont pas le même sens d'une icône à l'autre.
LOCAL = {
    'comms/meetrec': {'enregistre': ('en enregistrement', 'recording')},
    'gaming/record': {'enregistre': ('en enregistrement', 'recording')},
    'creative/save': {'enregistre': ('enregistré', 'saved')},
    'daily/alarm-clock': {'regle': ('réglé', 'set'), 'off': ('désactivé', 'off')},
    'system/lock': {}, 'creative/bug': {'present': ('présent', 'present')},
    'home/washer': {'arret': ('arrêté', 'stopped')},
}

ENGLISH = {k: v for k, v in (line.split('=', 1) for line in '''
home/shutter=Roller shutter
home/lock=Door lock
home/door=Door
home/garage=Garage door
home/gate=Gate
home/thermostat=Thermostat / heating
home/ac=Air conditioning
home/fan=Fan
home/presence=Presence sensor
home/window=Window
home/alarm=Alarm
home/vacuum=Robot vacuum
home/camera=Camera
home/thermo=Temperature
home/humidity=Humidity
home/scene=Home Assistant scene
media/play-pause=Play / pause
media/next=Next track
media/previous=Previous track
media/track=Music: next track
media/audio-output=Audio output: speaker / headphones
media/mic=Microphone: live / muted / level
media/discord-mute=Discord: muted
media/discord-deafen=Discord: deafened
media/discord-voice=Discord: in voice
media/obs-live=OBS: streaming (LIVE)
media/obs-scene=OBS: scene changed
media/obs-source=OBS: source hidden
media/obs-replay=OBS: replay buffer saved
media/obs-vcam=OBS: virtual camera
media/screenshot=Screenshot (flash)
media/clip=Clip saved
system/lock=Lock the PC
system/sleep=Sleep
system/power=Power off
system/restart=Restart
system/brightness=Screen brightness
system/theme=Dark / light mode
system/wifi=Wi-Fi / network
system/battery=Battery
system/cpu=CPU (value)
system/gpu=GPU (value)
system/ram=RAM (value)
system/thermo=Temperature
system/clipboard=Clipboard
system/timer=Timer / stopwatch
system/pomodoro=Pomodoro
system/launch=Launch an application
system/folder=Folder
system/browser=Browser / URL
system/calc=Calculator
system/macro=Keyboard macro
system/desktops=Virtual desktops
system/display=Video output / display
gaming/gamepad=Gamepad
gaming/launch=Launch a game (Steam)
gaming/gamemode=Windows game mode
gaming/fps=FPS
gaming/ping=Ping / latency
gaming/record=Recording (Game Bar)
gaming/capture=Screenshot
gaming/trophy=Achievement unlocked
gaming/status=Online status
gaming/ptt=Voice chat (push-to-talk)
gaming/overlay=Overlay
gaming/rgb=RGB profile
gaming/crosshair=Crosshair
gaming/victory=Victory
gaming/endgame=End of game
comms/call=Call (incoming / answered / ended)
comms/camera=Video call: camera
comms/share=Screen sharing
comms/hand=Raise hand
comms/mail=Mail
comms/chat=Message / chat (unread)
comms/bell=Notification
comms/calendar=Calendar (meeting due soon)
comms/presence=Status (available / busy / away)
comms/meetrec=Meeting recording
comms/reaction=Reaction (thumb / heart)
comms/translate=Translation
comms/captions=Captions
creative/terminal=Terminal
creative/git-commit=Git: commit
creative/git-push=Git: push
creative/git-pull=Git: pull
creative/build=Build
creative/server=Local server
creative/deploy=Deployment
creative/breakpoint=Debugger: breakpoint
creative/debug-pause=Debugger: pause / resume
creative/editor=Code editor
creative/layers=Layers
creative/undo-redo=Undo / redo
creative/render=Video render
creative/export=Export
creative/eyedropper=Colour picker
creative/ruler-grid=Ruler / grid
creative/palette=Palette
creative/timeline=Timeline: marker
creative/save=Save
audio/output-switch=Audio output switch: five devices
audio/output-headphones=Output: headphones
audio/output-speakers=Output: speakers
audio/output-hdmi=Output: HDMI
audio/output-bluetooth=Output: Bluetooth
audio/output-soundbar=Output: soundbar
audio/input-switch=Input: headset mic ↔ USB / studio
audio/disconnected=Device disconnected / unavailable
audio/app-generic-ring=Application volume / ring
audio/app-generic-bar=Application volume / bar
audio/app-browser-ring=Application volume: browser / ring
audio/app-game-ring=Application volume: game / ring
audio/app-voice-ring=Application volume: voice / ring
audio/app-music-ring=Application volume: music / ring
audio/master-speaker-ring=Master volume / ring
audio/master-speaker-bar=Master volume / bar
'''.strip().splitlines())}

FRENCH = {
    'audio/output-headphones': 'Sortie : casque', 'audio/output-speakers': 'Sortie : enceintes',
    'audio/output-hdmi': 'Sortie : HDMI', 'audio/output-bluetooth': 'Sortie : Bluetooth',
    'audio/output-soundbar': 'Sortie : barre de son', 'audio/app-generic-ring': 'Volume application / anneau',
    'audio/app-generic-bar': 'Volume application / barre', 'audio/app-browser-ring': 'Volume application : navigateur / anneau',
    'audio/app-game-ring': 'Volume application : jeu / anneau', 'audio/app-voice-ring': 'Volume application : vocal / anneau',
    'audio/app-music-ring': 'Volume application : musique / anneau',
}

# Transitions des icônes ajoutées : « animation départ arrivée ».
ADDED_ANIMS = {k: [tuple(a.split()) for a in v.split(', ')] for k, v in (line.split('=', 1) for line in '''
home/washer=lancer arret lavage, finir lavage arret
home/doorbell=sonner repos sonne, repondre sonne repos
home/tv=allumer off on, eteindre on off
home/coffee=preparer froid pret, vider pret froid
home/lamp=allumer off on, eteindre on off
home/car=brancher garee charge, partir charge garee
media/shuffle=activer off on, desactiver on off
media/repeat=activer off tout, titre tout un, couper un off
media/equalizer=lancer arret joue, stopper joue arret
media/spotify=lancer pause lecture, pauser lecture pause
media/twitch=lancer hors-ligne en-direct, couper en-direct hors-ligne
media/youtube=ouvrir repos repos
media/vinyl=lancer arret joue, arreter joue arret
media/soundboard=jouer repos repos
system/settings=ouvrir repos repos
system/update=installer disponible a-jour, nouvelle a-jour disponible
system/download=telecharger pret fini, nouveau fini pret
system/trash=vider repos repos
system/search=chercher repos repos
system/keyboard=taper repos repos
system/click=cliquer repos repos
system/copy=copier repos repos
system/select-all=selectionner repos repos
system/tab-new=ouvrir repos repos
system/close=fermer repos repos
media/sound=couper actif muet, retablir muet actif
system/plugin=ajouter repos repos
system/vpn=connecter coupe protege, couper protege coupe
system/bluetooth=connecter off on, deconnecter on off
system/airplane=activer off on, desactiver on off
system/printer=imprimer repos repos
system/toggle=allumer off on, eteindre on off
system/link=ouvrir repos repos
system/api=envoyer repos succes, echouer repos erreur
gaming/dice=lancer-5 1 5, lancer-6 5 6, lancer-1 6 1
gaming/sword=frapper repos repos
gaming/potion=remplir vide pleine, boire pleine vide
gaming/ghost=cacher visible invisible, montrer invisible visible
comms/send=envoyer repos repos
comms/emoji=sourire-neutre sourire neutre, neutre-sourire neutre sourire, neutre-triste neutre triste, clin-oeil sourire sourire
comms/confetti=lancer repos repos
creative/brush=peindre repos repos
creative/magic=appliquer repos repos
creative/crop=recadrer repos repos
creative/cut=couper repos repos
creative/pencil=ecrire repos repos
creative/image=ouvrir repos repos
creative/cube=tourner repos repos
creative/bug=corriger present corrige, revenir corrige present
daily/sun=briller repos repos
daily/rain=pleuvoir repos repos
daily/storm=gronder repos repos
daily/snow=neiger repos repos
daily/alarm-clock=regler off regle, sonner regle sonne, arreter sonne off
daily/stopwatch=demarrer repos court, arreter court repos
daily/map-pin=situer repos repos
daily/cart=ajouter vide plein, vider plein vide
daily/gift=ouvrir repos repos
daily/heart=aimer vide aime, retirer aime vide
daily/star=noter vide pleine, retirer pleine vide
daily/fire=allumer eteint allume, eteindre allume eteint
daily/dumbbell=soulever repos repos
daily/robot=repondre repos parle, finir parle repos
'''.strip().splitlines())}


def state(key, name):
    return LOCAL.get(key, {}).get(name) or STATES.get(name, (name, name))


def label(key, entry, new):
    """(libellé fr, libellé en, mots-clés fr, mots-clés en) ; les mots-clés connus sont conservés."""
    if new:
        return new[0], new[1], [new[0], *new[2]], [new[1], *new[3]]
    fr = FRENCH.get(key, entry['label_fr'])
    en = ENGLISH.get(key, entry['label_en'])
    names = [s['id'] for s in entry['states']]
    extend = lambda words, more: list(dict.fromkeys([*words, *more]))
    return (fr, en, extend(entry['keywords_fr'], [fr, *(state(key, n)[0] for n in names)]),
            extend(entry['keywords_en'], [en, *(state(key, n)[1] for n in names)]))
