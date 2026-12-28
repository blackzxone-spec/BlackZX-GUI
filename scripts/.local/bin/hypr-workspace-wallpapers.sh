#!/usr/bin/env bash
# Обои по рабочим столам 1–9 через hyprpaper IPC (hyprctl hyprpaper wallpaper).
# Слушает socket2.sock Hyprland (python3 вместо socat), на workspace>>N / focusedmon>>*
# ставит фон монитора активного воркспейса из таблицы ниже.
set -u

# Защита от двойного запуска (конфиг может запустить скрипт дважды: .conf и .lua)
[[ $(pgrep -fc "[h]ypr-workspace-wallpapers.sh$") -gt 1 ]] && exit 0

DIR="$HOME/Pictures/Wallpapers"
declare -A WP=(
  [1]="$DIR/han-solo-is-a-revolution-1q.jpg"
  [2]="$DIR/ahsoka-tano-path-hx.jpg"
  [3]="$DIR/2025-star-wars-andor-season-2-bv.jpg"
  [4]="$DIR/1star-wars-may-the-3840x2160-22373.jpg"
  [5]="$DIR/SW.jpg"
  [6]="$HOME/Изображения/wallpaperflare.com_wallpaper.jpg"
  [7]="$HOME/Изображения/wallpaperflare.com_wallpaper (2).jpg"
  [8]="$HOME/Изображения/star-wars-the-mandalorian-and-grogu-5k-new-kh.jpg"
  [9]="$HOME/Изображения/star-wars-the-dark-side-dominion-b2.jpg"
)

apply() { # $1 = workspace 1..5, $2 = monitor (опционально)
  local img="${WP[$1]:-}" mon="${2:-}"
  [[ -n "$img" && -f "$img" ]] || return 0
  if [[ -z "$mon" ]]; then
    mon=$(hyprctl activeworkspace -j 2>/dev/null | jq -r '.monitor // empty')
  fi
  [[ -n "$mon" ]] || return 0
  hyprctl hyprpaper wallpaper "$mon,$img" >/dev/null 2>&1 \
    && echo "[$(date +%H:%M:%S)] ws=$1 mon=$mon -> ${img##*/}"
}

# 1. Демон обоев: запустить hyprpaper, если не запущен; ждать его IPC-сокет <= 5с
if ! pgrep -x hyprpaper >/dev/null; then
  nohup hyprpaper >/dev/null 2>&1 &
fi
sock="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/hypr/${HYPRLAND_INSTANCE_SIGNATURE:-}/.hyprpaper.sock"
for _ in $(seq 1 10); do
  [[ -S "$sock" ]] && break
  sleep 0.5
done

# 2. Стартовый фон для текущего активного воркспейса
ws=$(hyprctl activeworkspace -j 2>/dev/null | jq -r '.id // 1')
apply "${ws:-1}"

# 3. Слушатель событий socket2.sock (python3 заменяет отсутствующий socat)
fifo=$(mktemp -u); mkfifo "$fifo"
python3 - "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/hypr/${HYPRLAND_INSTANCE_SIGNATURE:-}/.socket2.sock" >"$fifo" <<'PY' &
import os, socket, sys, time
path = sys.argv[1]
while True:
    try:
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(path)
        buf = b""
        while True:
            d = s.recv(4096)
            if not d:
                break
            buf += d
            while b"\n" in buf:
                line, buf = buf.split(b"\n", 1)
                print(line.decode("utf-8", "replace"), flush=True)
    except OSError:
        time.sleep(1)
PY
listener=$!
trap 'kill "$listener" 2>/dev/null; rm -f "$fifo"' EXIT

# 4. Реакция на события
while IFS= read -r line; do
  case "$line" in
    "workspace>>"*)   apply "${line#workspace>>}" ;;
    "focusedmon>>"*)  rest="${line#focusedmon>>}"; apply "${rest##*,}" "${rest%%,*}" ;;
  esac
done < "$fifo"