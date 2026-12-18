#!/usr/bin/env python3
import os
import re
import subprocess
import gi
import cairo

gi.require_version('Gtk', '3.0')
gi.require_version('Gdk', '3.0')
try:
    gi.require_version('GtkLayerShell', '0.1')
    gi.require_version('PangoCairo', '1.0')
except ValueError:
    pass

from gi.repository import Gtk, GLib, Gdk, GtkLayerShell, Pango, PangoCairo

TARGET_FILE = "/home/blzx/ai/basalt/models/Qwen4-35B-A3B-NVFP4.basalt"
TARGET_TOTAL = 45324505088.0
ARIA2_LOG = "/tmp/qwen4-aria2.log"

UNITS = {"B": 1, "KiB": 1024, "MiB": 1024**2, "GiB": 1024**3}

class DownloadBar(Gtk.Window):
    def __init__(self, monitor):
        super().__init__(type=Gtk.WindowType.TOPLEVEL)
        self.progress = None

        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_monitor(self, monitor)
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.OVERLAY)
        GtkLayerShell.set_namespace(self, "dl-bar-overlay")
        GtkLayerShell.set_exclusive_zone(self, -1)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.NONE)

        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.BOTTOM, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.RIGHT, True)

        self.set_decorated(False)
        self.set_app_paintable(True)
        self.set_accept_focus(False)
        self.set_focus_on_map(False)

        screen = self.get_screen()
        visual = screen.get_rgba_visual()
        if visual is not None:
            self.set_visual(visual)

        geom = monitor.get_geometry()
        self.set_size_request(geom.width, 28)

        self.connect("realize", self.on_realize)
        self.connect("draw", self.on_draw)

        self.show_all()
        GLib.timeout_add(800, self.tick)

    def on_realize(self, widget):
        try:
            gdk_win = self.get_window()
            if gdk_win:
                gdk_win.set_pass_through(True)
                # Use a safer way to set input shape if possible, 
                # but set_pass_through(True) is usually sufficient for click-through.
        except Exception:
            pass

    def get_latest_download(self):
        aria2_file = TARGET_FILE + ".aria2"
        aria2c_active = False
        try:
            aria2c_active = subprocess.run(["pgrep", "-x", "aria2c"], capture_output=True).returncode == 0
        except Exception:
            pass

        if os.path.exists(aria2_file) or aria2c_active:
            try:
                if not os.path.exists(ARIA2_LOG):
                    return 0.01
                with open(ARIA2_LOG, "r", encoding="utf-8", errors="ignore") as f:
                    f.seek(0, os.SEEK_END)
                    size = f.tell()
                    f.seek(max(0, size - 8192))
                    lines = f.readlines()

                for line in reversed(lines):
                    m = re.search(r'(\d+(?:\.\d+)?)(GiB|MiB|KiB|B)/(\d+(?:\.\d+)?)(GiB|MiB|KiB|B)', line)
                    if m:
                        cur = float(m.group(1)) * UNITS[m.group(2)]
                        tot = float(m.group(3)) * UNITS[m.group(4)]
                        if tot > 0:
                            return min(cur / tot, 0.9999)
                    m_pct = re.search(r'\((\d+(?:\.\d+)?)\%\)', line)
                    if m_pct:
                        return min(float(m_pct.group(1)) / 100.0, 0.9999)
                return 0.01
            except Exception:
                return 0.01

        if os.path.exists(TARGET_FILE):
            try:
                sz = os.path.getsize(TARGET_FILE)
                if sz >= TARGET_TOTAL:
                    return None
                return min(sz / TARGET_TOTAL, 0.9999)
            except Exception:
                return None
        return None

    def tick(self):
        self.progress = self.get_latest_download()
        if self.progress is None:
            if self.get_visible():
                self.hide()
        else:
            if not self.get_visible():
                self.show_all()
            self.queue_draw()
        return True

    def on_draw(self, widget, cr):
        cr.set_operator(cairo.OPERATOR_SOURCE)
        cr.set_source_rgba(0, 0, 0, 0)
        cr.paint()

        if self.progress is None:
            return False

        cr.set_operator(cairo.OPERATOR_OVER)
        w = widget.get_allocated_width()
        h = widget.get_allocated_height()

        bar_h = 4
        fill_w = max(4.0, w * self.progress)

        # Тёмная подложка полоски
        cr.set_source_rgba(0.05, 0.08, 0.06, 0.65)
        cr.rectangle(0, h - bar_h, w, bar_h)
        cr.fill()

        # Ярко-зелёный прогресс
        cr.set_source_rgba(0.18, 0.90, 0.42, 0.98)
        cr.rectangle(0, h - bar_h, fill_w, bar_h)
        cr.fill()

        # Капсула с текстом XX.XX%
        text = f"{self.progress * 100:.2f}%"
        layout = PangoCairo.create_layout(cr)
        layout.set_font_description(Pango.FontDescription("Sans Bold 10"))
        layout.set_text(text, -1)
        tw, th = layout.get_pixel_size()

        pad_x, pad_y = 7, 2
        box_w = tw + pad_x * 2
        box_h = th + pad_y * 2
        box_x = min(max(4.0, fill_w - box_w / 2.0), w - box_w - 4.0)
        box_y = max(0.0, h - bar_h - box_h - 1.0)

        cr.set_source_rgba(0.06, 0.08, 0.10, 0.88)
        cr.rectangle(box_x, box_y, box_w, box_h)
        cr.fill()

        cr.set_source_rgba(0.25, 0.95, 0.48, 1.0)
        cr.move_to(box_x + pad_x, box_y + pad_y)
        PangoCairo.show_layout(cr, layout)

        return False

def main():
    display = Gdk.Display.get_default()
    mon = display.get_monitor(0)
    DownloadBar(mon)
    Gtk.main()

if __name__ == "__main__":
    main()
