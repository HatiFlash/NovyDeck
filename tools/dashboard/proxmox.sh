#!/usr/bin/env bash
# Crée un petit conteneur Proxmox avec le tableau de bord de NovyDeck, démarré avec le serveur.
# À lancer dans le terminal du serveur Proxmox (Nœud → Shell). Ne touche à aucun conteneur existant.
set -euo pipefail
REF=${REF:-main}
NAME=novydeck-dashboard
BRIDGE=${BRIDGE:-vmbr0}
FILES="server.mjs sources.mjs example.mjs public/index.html public/app.js public/style.css"

stop() { echo "Arrêt : $*" >&2; exit 1; }
[ "$(id -u)" = 0 ] || stop "lance cette commande en root."
command -v pct >/dev/null && command -v pveam >/dev/null || stop "ce n'est pas un serveur Proxmox."
if pct list | awk 'NR>1 {print $NF}' | grep -qx "$NAME"; then stop "le conteneur $NAME existe déjà."; fi

# Un stockage pour le conteneur, un autre (souvent « local ») pour le modèle Debian.
pick() { pvesm status --content "$1" | awk 'NR>1 && $3=="active" {print $1; exit}'; }
DISK=${DISK:-$(pick rootdir)}
STORE=${STORE:-$(pick vztmpl)}
[ -n "$DISK" ] && [ -n "$STORE" ] || stop "aucun stockage n'accepte les conteneurs."

echo "Clés : colle-les maintenant, ou appuie sur Entrée pour les ajouter plus tard. Rien ne s'affiche."
ask() { local value=; read -rsp "  $1 : " value </dev/tty || true; echo >&2; printf '%s' "${value//[^A-Za-z0-9_.=-]/}"; }
GOAT=$(ask "Jeton GoatCounter")
STATS=$(ask "Clé des statistiques")

echo "Modèle Debian..."
pveam update >/dev/null || true
MODEL=$(pveam available --section system | awk '$2 ~ /^debian-1[23]-standard.*_amd64/ {print $2}' | sort -V | tail -1)
[ -n "$MODEL" ] || stop "modèle Debian introuvable."
pveam list "$STORE" | grep -q "$MODEL" || pveam download "$STORE" "$MODEL"

ID=$(pvesh get /cluster/nextid)
echo "Conteneur $ID..."
pct create "$ID" "$STORE:vztmpl/$MODEL" --hostname "$NAME" --unprivileged 1 --features nesting=1 --cores 1 --memory 256 --swap 256 \
  --rootfs "$DISK:3" --net0 "name=eth0,bridge=$BRIDGE,ip=dhcp" --onboot 1 --start 1 >/dev/null
trap 'echo "Le conteneur $ID est resté inachevé. Pour le retirer : pct stop $ID; pct destroy $ID" >&2' ERR

inside() { pct exec "$ID" -- env LC_ALL=C.UTF-8 DEBIAN_FRONTEND=noninteractive bash -c "$1"; }
for _ in $(seq 30); do inside 'getent hosts deb.debian.org >/dev/null' && break; sleep 1; done
echo "Installation de Node..."
inside 'apt-get -qq update && apt-get -qq install -y --no-install-recommends nodejs curl ca-certificates nano >/dev/null'
inside "set -e; id novydeck >/dev/null 2>&1 || useradd --system --shell /usr/sbin/nologin novydeck; mkdir -p /opt/novydeck/public; cd /opt/novydeck
for f in $FILES; do curl -fsSL --retry 3 -o \$f https://raw.githubusercontent.com/HatiFlash/NovyDeck/$REF/tools/dashboard/\$f; done"

# Les clés passent par l'entrée du programme : elles n'apparaissent pas dans la liste des processus.
printf 'GOATCOUNTER_TOKEN=%s\nSTATS_KEY=%s\nDASHBOARD_PASSWORD=\nGITHUB_TOKEN=\n' "$GOAT" "$STATS" |
  pct exec "$ID" -- bash -c 'umask 077; cat > /etc/novydeck-dashboard.env'
pct exec "$ID" -- bash -c 'cat > /etc/systemd/system/novydeck-dashboard.service' <<'UNIT'
[Unit]
Description=Tableau de bord NovyDeck
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/bin/node /opt/novydeck/server.mjs
EnvironmentFile=/etc/novydeck-dashboard.env
User=novydeck
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
UNIT
inside 'systemctl daemon-reload && systemctl -q enable --now novydeck-dashboard'
for _ in $(seq 15); do inside 'curl -fs -o /dev/null http://localhost:8090/' && UP=1 && break; sleep 1; done
[ "${UP:-}" = 1 ] || { trap - ERR; stop "la page ne répond pas. Journal : pct exec $ID -- journalctl -u novydeck-dashboard -n 30"; }

IP=$(inside "hostname -I | cut -d' ' -f1")
echo
echo "C'est en route : http://$IP:8090"
echo "Ajouter ou changer une clé : pct exec $ID -- nano /etc/novydeck-dashboard.env, puis pct reboot $ID"
