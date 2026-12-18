#!/usr/bin/env python3
"""Демон долгого удержания одного пальца на Function Trackpad Mouse.

Читает события напрямую из /dev/input/event* (без сторонних зависимостей кроме stdlib;
python-evdev не установлен в системе и недоступен для установки без sudo).
Логика "удержание": после последнего движения трекпада нет событий HOLD_SECONDS — значит,
палец зажат неподвижно → вызываем скрипт копирования/вставки один раз за серию тишины.
Любое новое движение перезаряжает детектор на следующее удержание.
"""
import os, re, select, struct, subprocess, sys, time

HOLD_SECONDS = 1.2          # сколько тишины считается долгой паузой (удержанием)
POLL_TIMEOUT = 0.15         # интервал опроса файла устройства
COPY_PASTE = os.path.expanduser("~/.config/hypr/gesture-copy-paste.sh")
TRACKPAD_NAME = "Function Trackpad Mouse"
INPUT_DEVICES_FILE = "/proc/bus/input/devices"
EVENT_SIZE = 24             # struct input_event на x86_64 Linux: sec(8) usec(4) pad(4) type(2) code(2) value(4)

def find_trackpad_event():
    with open(INPUT_DEVICES_FILE, "r") as f:
        content = f.read()
    for block in content.split("\n\n"):
        if TRACKPAD_NAME not in block:
            continue
        m = re.search(r"Handlers=[^\n]*?(event\d+)", block)
        if m:
            return "/dev/input/%s" % m.group(1)
    raise RuntimeError("Function Trackpad Mouse не найден в %s" % INPUT_DEVICES_FILE)

# корректный разбор без внешних зависимостей (layout x86_64 Linux input_event)
def parse_events2(data):
    out = []
    for off in range(0, len(data) - EVENT_SIZE + 1, EVENT_SIZE):
        c = data[off:off+EVENT_SIZE]
        sec   = struct.unpack('<q', c[0:8])[0]
        usec  = struct.unpack('<i', c[8:12])[0]
        ev_type = struct.unpack('<H', c[12:14])[0]
        ev_code = struct.unpack('<H', c[14:16])[0]
        val   = struct.unpack('<i', c[16:20])[0]
        out.append((sec, usec, ev_type, ev_code, val))
    return out

def main():
    path = find_trackpad_event()
    print(f"trackpad_hold: читаю {path} ({TRACKPAD_NAME})", flush=True)
    fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
    last_motion = None   # время последнего реального движения; None пока ничего не было
    armed = True         # можно ли снова сработать на тишине после движения
    while True:
        try:
            r, _, _ = select.select([fd], [], [], POLL_TIMEOUT)
            if not r:
                now = time.time()
                if armed and last_motion is not None and (now - last_motion) >= HOLD_SECONDS:
                    print(f"trackpad_hold: удержание {HOLD_SECONDS}с без движения → copy/paste", flush=True)
                    try:
                        subprocess.run([COPY_PASTE], check=False, timeout=5)
                    except Exception as e:
                        print(f"trackpad_hold: ошибка запуска скрипта: {e}", file=sys.stderr, flush=True)
                    armed = False   # ждём нового движения для перезарядки
                continue
            data = os.read(fd, EVENT_SIZE * 64)
            if not data:
                time.sleep(0.05); continue
            for _sec, _usec, ev_type, ev_code, val in parse_events2(data):
                # считаем реальным движением только REL-события с ненулевым значением (не шумом/SYN)
                if ev_type == 2 and abs(val) > 0:   # EV_REL=2
                    last_motion = time.time()
                    armed = True      # новое движение — детектор готов к следующему удержанию
        except OSError as e:
            print(f"trackpad_hold: ошибка чтения {path}: {e} (повтор через 1с)", file=sys.stderr, flush=True)
            time.sleep(1.0)

if __name__ == "__main__":
    main()
