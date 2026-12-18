#!/usr/bin/env python3
"""Единственный обработчик трёх типов жестов трекпада для Function Trackpad Mouse.

Заменяет нативные hl.gesture-правила в user.lua и старый hold-демон (trackpad_hold.py) —
не дублировать логику здесь и там одновременно. Rice не перезаписывает этот файл при обновлениях;
все настройки правятся через gestures-custom.json рядом с ним (создаётся автоматически по умолчанию).

Типы жестов:
  - 3 пальца, свайп → обмен окна под курсором/активного с соседним в направлении движения
    (hl.dsp.window.swap({ direction = ... }) или { next = true } если движение незначительно)
  - 2 пальца влево/вправо → переключение воркспейсов на текущем мониторе (каждый экран независимо)
    (hl.dsp.focus({ workspace = '+1' | '-1' }) — тот же нативный паттерн, что rice использует для SUPER+Right/Left)
  - 4 пальца свайп вниз → закрыть активное окно (hl.dsp.window.close());
  - долгое удержание одного пальца без движения → копировать выделение (Ctrl+C через ydotool);
    если буфер обмена пуст или ничего не скопировалось после Ctrl+C → вставить из буфера (Ctrl+V)
"""
import json
import os
import subprocess
import time
from pathlib import Path
from evdev import InputDevice, ecodes, list_devices

CONFIG_PATH = Path.home() / ".config/hypr/gestures-custom.json"
LOG_PATH = Path("/tmp/trackpad_gestures.log")
DEFAULT_CONFIG = {
    "device_name_contains": "Function Trackpad",
    "hold_one_finger_sec": 0.65,
    "hold_move_tolerance": 25,
    "swipe_two_finger_dx": 140,
    "swipe_three_finger_dist": 120,
    "swipe_four_finger_dist": 100,
    "idle_reset_sec": 0.6,
}


def load_config() -> dict:
    if not CONFIG_PATH.exists():
        CONFIG_PATH.parent.mkdir(parents=True, exist_ok=True)
        CONFIG_PATH.write_text(json.dumps(DEFAULT_CONFIG, indent=2), encoding="utf-8")
        return dict(DEFAULT_CONFIG)
    try:
        data = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
        return {**DEFAULT_CONFIG, **data}
    except Exception:
        return dict(DEFAULT_CONFIG)


def log(msg: str) -> None:
    try:
        with open(LOG_PATH, "a", encoding="utf-8") as f:
            f.write(f"[{time.strftime('%Y-%m-%d %H:%M:%S')}] {msg}\n")
            f.flush()
    except Exception:
        pass


def run_cmd(args: list[str]) -> str:
    try:
        res = subprocess.run(args, capture_output=True, text=True, timeout=3)
        return res.stdout.strip()
    except Exception:
        return ""


def hypr_eval(lua_expr: str) -> None:
    # нативные диспетчеры через eval-форму (проверено на Hyprland 0.57.2 — прямая форма
    # `hyprctl dispatch <cmd>` не парсится CLI в этой версии и возвращает ошибку синтаксиса)
    log(f"hypr_eval: {lua_expr}")
    subprocess.run(["hyprctl", "eval", lua_expr], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def copy_or_paste() -> None:
    primary = run_cmd(["wl-paste", "--primary", "--no-newline"])
    if primary.strip():
        # Ctrl+C через ydotool (keycodes: 29=Ctrl, 46=C)
        log("hold: копировать выделение (Ctrl+C)")
        subprocess.run(["ydotool", "key", "29:1", "46:1", "46:0", "29:0"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        # Ctrl+V через ydotool (keycodes: 29=Ctrl, 47=V)
        log("hold: вставить из буфера (Ctrl+V)")
        subprocess.run(["ydotool", "key", "29:1", "47:1", "47:0", "29:0"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def swap_window_by_swipe(dx: int, dy: int, threshold: int) -> None:
    if abs(dx) < threshold and abs(dy) < threshold:
        log(f"3-finger swipe (незначительный): next window")
        hypr_eval("hl.dispatch(hl.dsp.window.swap({ next = true }))")
        return
    if abs(dx) >= abs(dy):
        direction = "right" if dx > 0 else "left"
    else:
        direction = "down" if dy > 0 else "up"
    log(f"3-finger swipe: swap {direction} (dx={dx}, dy={dy})")
    hypr_eval(f"hl.dispatch(hl.dsp.window.swap({{ direction = '{direction}' }}))")


def close_active_window() -> None:
    # нативный диспетчер закрытия активного окна (проверено на Hyprland 0.57.2)
    log("4-finger down swipe: close window")
    hypr_eval("hl.dispatch(hl.dsp.window.close())")


def four_finger_down_swipe(dy: int, dx: int, threshold: int) -> bool:
    if dy > threshold and abs(dy) > abs(dx):
        close_active_window()
        return True
    log(f"4-finger swipe ignored (dy={dy}, dx={dx}, threshold={threshold})")
    return False


def workspace_two_finger(dx: int, threshold: int) -> None:
    if abs(dx) < threshold:
        return
    ws = "+1" if dx > 0 else "-1"
    log(f"2-finger swipe: workspace {ws} (dx={dx})")
    hypr_eval(f"hl.dispatch(hl.dsp.focus({{ workspace = '{ws}' }}))")


def _abs_codes(dev: InputDevice) -> set[int]:
    codes: set[int] = set()
    try:
        for it in dev.capabilities().get(ecodes.EV_ABS, []):
            c = it[0] if isinstance(it, tuple) else (it.code if hasattr(it, "code") else it)
            codes.add(c)
    except Exception:
        pass
    return codes


def find_mt_device(name_part: str) -> InputDevice | None:
    """Ищет все /dev/input/event* с именем-фильтром и строго выбирает интерфейс мультитача.

    Возвращает только устройство, у которого есть ABS_MT_SLOT и ABS_MT_TRACKING_ID; остальные закрываются.
    """
    for path in list_devices():
        try:
            dev = InputDevice(path)
        except Exception:
            continue
        name = (dev.name or "").lower()
        if name_part.lower() not in name:
            try:
                dev.close()
            except Exception:
                pass
            continue
        codes = _abs_codes(dev)
        if ecodes.ABS_MT_SLOT in codes and ecodes.ABS_MT_TRACKING_ID in codes:
            log(f"device selected: {path} '{dev.name}' (MT slots+tracking id, ABS={sorted(codes)})")
            return dev
        log(f"skipped non-MT device: {path} '{dev.name}' (ABS={sorted(codes)})")
        try:
            dev.close()
        except Exception:
            pass
    log(f"no MT device matching '{name_part}' found")
    return None


def _device_alive(dev: InputDevice) -> bool:
    try:
        if not os.path.exists(dev.path):
            return False
        # проверка, что дескриптор ещё валиден (не закрылся/не отключился)
        os.fstat(dev.fd)
        return True
    except Exception:
        return False


class TrackpadTracker:
    """Состояние касаний и жеста; жёсткий сброс при простое > idle_reset_sec или SYN_DROPPED."""

    def __init__(self, cfg: dict) -> None:
        self.cfg = cfg
        self.active_slots: set[int] = set()
        self.slot_pos: dict[int, tuple[int | None, int | None]] = {}
        self.start_pos: dict[int, tuple[int | None, int | None]] = {}
        self.cur_slot = 0
        self.hold_start: float | None = None
        self.hold_origin: tuple[int | None, int | None] = (None, None)
        self.hold_fired = False
        self.gesture_fingers = 0
        self.gesture_start_avg: tuple[float, float] | None = None
        self.gesture_cur_avg: tuple[float, float] | None = None
        self.last_event_time = time.monotonic()

    def reset_all(self, reason: str) -> None:
        if self.active_slots or self.gesture_fingers > 0 or self.hold_start is not None:
            log(f"state reset ({reason})")
        self.active_slots.clear()
        self.slot_pos.clear()
        self.start_pos.clear()
        self.cur_slot = 0
        self.hold_start = None
        self.hold_origin = (None, None)
        self.hold_fired = False
        self.gesture_fingers = 0
        self.gesture_start_avg = None
        self.gesture_cur_avg = None

    def avg_xy(self, mapping: dict[int, tuple[int | None, int | None]]) -> tuple[float, float] | None:
        pts = [(x, y) for x, y in mapping.values() if x is not None and y is not None]
        if not pts:
            return None
        return (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts))

    def handle_event(self, ev, now: float) -> None:
        self.last_event_time = now
        if ev.type == ecodes.EV_ABS:
            if ev.code == ecodes.ABS_MT_SLOT:
                self.cur_slot = ev.value
            elif ev.code == ecodes.ABS_MT_TRACKING_ID:
                if ev.value >= 0:
                    self.active_slots.add(self.cur_slot)
                    self.slot_pos[self.cur_slot] = (None, None)
                    self.start_pos[self.cur_slot] = (None, None)
                else:
                    self.active_slots.discard(self.cur_slot)
                    self.slot_pos.pop(self.cur_slot, None)
                    self.start_pos.pop(self.cur_slot, None)
            elif ev.code == ecodes.ABS_MT_POSITION_X:
                _, y = self.slot_pos.get(self.cur_slot, (None, None))
                self.slot_pos[self.cur_slot] = (ev.value, y)
                if self.start_pos.get(self.cur_slot, (None, None))[0] is None:
                    self.start_pos[self.cur_slot] = (ev.value, self.start_pos.get(self.cur_slot, (None, None))[1])
            elif ev.code == ecodes.ABS_MT_POSITION_Y:
                x, _ = self.slot_pos.get(self.cur_slot, (None, None))
                self.slot_pos[self.cur_slot] = (x, ev.value)
                if self.start_pos.get(self.cur_slot, (None, None))[1] is None:
                    self.start_pos[self.cur_slot] = (self.start_pos.get(self.cur_slot, (None, None))[0], ev.value)
        elif ev.type == ecodes.EV_SYN and ev.code in (ecodes.SYN_REPORT, ecodes.SYN_MT_REPORT):
            count = len(self.active_slots)

            if count == 1 and self.gesture_fingers == 0:
                if self.hold_start is None:
                    self.hold_start = now
                    self.hold_origin = self.slot_pos.get(next(iter(self.active_slots)), (None, None))
                    self.hold_fired = False
            else:
                self.hold_start = None
                self.hold_origin = (None, None)
                self.hold_fired = False

            if count >= 2:
                if self.gesture_fingers == 0:
                    self.gesture_fingers = count
                    self.gesture_start_avg = self.avg_xy(self.start_pos)
                else:
                    self.gesture_fingers = max(self.gesture_fingers, count)
                self.gesture_cur_avg = self.avg_xy(self.slot_pos)
            elif count == 0 and self.gesture_fingers > 0:
                # все пальцы отпущены — жест завершается и состояние сбрасывается полностью
                if self.gesture_start_avg and self.gesture_cur_avg:
                    dx = int(self.gesture_cur_avg[0] - self.gesture_start_avg[0])
                    dy = int(self.gesture_cur_avg[1] - self.gesture_start_avg[1])
                    log(f"swipe end ({self.gesture_fingers}-finger, dx={dx}, dy={dy})")
                    if self.gesture_fingers == 2:
                        workspace_two_finger(dx, self.cfg["swipe_two_finger_dx"])
                    elif self.gesture_fingers >= 4:
                        four_finger_down_swipe(dy, dx, self.cfg["swipe_four_finger_dist"])
                    else:
                        swap_window_by_swipe(dx, dy, self.cfg["swipe_three_finger_dist"])
                self.reset_all("all fingers released")
        elif ev.type == ecodes.EV_SYN and ev.code == ecodes.SYN_DROPPED:
            # потерянные события — жёсткий сброс всего состояния касаний/жеста
            log("SYN_DROPPED received")
            self.reset_all("SYN_DROPPED")

    def tick(self, now: float) -> None:
        """Вызывается каждый проход цикла; проверяет простое и удержание одного пальца."""
        if now - self.last_event_time > self.cfg["idle_reset_sec"]:
            self.reset_all(f"idle gap {now - self.last_event_time:.2f}s")
            return

        # Проверка долгого удержания 1 пальца (только если события поступают регулярно)
        if len(self.active_slots) == 1 and not self.hold_fired and self.hold_start is not None:
            only_slot = next(iter(self.active_slots))
            cx, cy = self.slot_pos.get(only_slot, (None, None))
            ox, oy = self.hold_origin
            moved = False
            if cx is not None and cy is not None and ox is not None and oy is not None:
                if abs(cx - ox) > self.cfg["hold_move_tolerance"] or abs(cy - oy) > self.cfg["hold_move_tolerance"]:
                    moved = True
            if moved:
                self.hold_start = now
                self.hold_origin = (cx, cy)
            elif now - self.hold_start >= self.cfg["hold_one_finger_sec"]:
                copy_or_paste()
                self.hold_fired = True


def watch_device(dev: InputDevice, cfg: dict) -> None:
    os.set_blocking(dev.fd, False)
    tracker = TrackpadTracker(cfg)
    last_alive_check = time.monotonic()

    while True:
        now = time.monotonic()

        # периодическая проверка живости устройства (Bluetooth-переподключение и т.п.)
        if now - last_alive_check > 2.0:
            if not _device_alive(dev):
                log(f"device {dev.path} disappeared; rescanning")
                return
            last_alive_check = now

        try:
            events = list(dev.read())
        except BlockingIOError:
            events = []
        except OSError as e:
            log(f"read error on {dev.path}: {e}; rescanning")
            return

        for ev in events:
            tracker.handle_event(ev, time.monotonic())

        tracker.tick(time.monotonic())

        time.sleep(0.01)


def main() -> None:
    while True:
        cfg = load_config()
        dev = find_mt_device(cfg["device_name_contains"])
        if dev is None:
            log("waiting for MT trackpad device...")
            time.sleep(2)
            continue
        try:
            watch_device(dev, cfg)
        finally:
            try:
                dev.close()
            except Exception:
                pass
        time.sleep(1)


if __name__ == "__main__":
    main()
