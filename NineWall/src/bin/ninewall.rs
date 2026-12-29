use ninewall::*;
use std::{
    env,
    ffi::{c_char, c_void, CStr, CString, OsStr},
    fs,
    os::unix::{ffi::OsStrExt, net::UnixDatagram},
    process::{Command, Stdio},
    ptr::null_mut as nil,
};
type P = *mut c_void;
type S = *const c_char;
extern "C" {
    fn gtk_init(a: P, b: P);
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(t: i32) -> P;
    fn gtk_window_set_title(w: P, s: S);
    fn gtk_window_set_icon_from_file(w: P, s: S, e: P) -> i32;
    fn gtk_window_set_resizable(w: P, r: i32);
    fn gtk_container_add(w: P, c: P);
    fn gtk_fixed_new() -> P;
    fn gtk_fixed_put(f: P, w: P, x: i32, y: i32);
    fn gtk_drawing_area_new() -> P;
    fn gtk_widget_set_size_request(w: P, x: i32, y: i32);
    fn gtk_widget_set_can_focus(w: P, f: i32);
    fn gtk_widget_has_focus(w: P) -> i32;
    fn gtk_widget_grab_focus(w: P);
    fn gtk_widget_add_events(w: P, e: i32);
    fn gtk_widget_queue_draw(w: P);
    fn gtk_widget_show_all(w: P);
    fn gtk_widget_set_tooltip_text(w: P, s: S);
    fn gtk_file_chooser_native_new(t: S, w: P, a: i32, yes: S, no: S) -> P;
    fn gtk_file_filter_new() -> P;
    fn gtk_file_filter_add_mime_type(f: P, s: S);
    fn gtk_file_filter_set_name(f: P, s: S);
    fn gtk_file_chooser_add_filter(d: P, f: P);
    fn gtk_native_dialog_run(d: P) -> i32;
    fn gtk_file_chooser_get_filename(d: P) -> *mut c_char;
    fn gtk_native_dialog_destroy(d: P);
    fn gtk_message_dialog_new(w: P, flags: i32, t: i32, b: i32, fmt: S, ...) -> P;
    fn gtk_dialog_run(d: P) -> i32;
    fn gtk_widget_destroy(w: P);
    fn g_signal_connect_data(w: P, n: S, cb: P, data: P, d: P, f: i32) -> u64;
    fn g_object_unref(p: P);
    fn g_free(p: P);
    fn gdk_event_get_keyval(e: P, k: *mut u32) -> i32;
    fn gdk_event_get_button(e: P, k: *mut u32) -> i32;
    fn gdk_pixbuf_new_from_file_at_scale(s: S, w: i32, h: i32, r: i32, e: P) -> P;
    fn gdk_pixbuf_apply_embedded_orientation(p: P) -> P;
    fn gdk_pixbuf_get_width(p: P) -> i32;
    fn gdk_pixbuf_get_height(p: P) -> i32;
    fn gdk_cairo_set_source_pixbuf(c: P, p: P, x: f64, y: f64);
    fn cairo_set_source_rgba(c: P, r: f64, g: f64, b: f64, a: f64);
    fn cairo_rectangle(c: P, x: f64, y: f64, w: f64, h: f64);
    fn cairo_fill(c: P);
    fn cairo_move_to(c: P, x: f64, y: f64);
    fn cairo_line_to(c: P, x: f64, y: f64);
    fn cairo_stroke(c: P);
    fn cairo_set_line_width(c: P, w: f64);
    fn cairo_select_font_face(c: P, s: S, i: i32, w: i32);
    fn cairo_set_font_size(c: P, h: f64);
    fn cairo_show_text(c: P, s: S);
    fn cairo_save(c: P);
    fn cairo_restore(c: P);
    fn cairo_clip(c: P);
    fn cairo_scale(c: P, x: f64, y: f64);
    fn cairo_translate(c: P, x: f64, y: f64);
    fn cairo_paint(c: P);
    fn cairo_image_surface_create(f: i32, w: i32, h: i32) -> P;
    fn cairo_surface_write_to_png(p: P, s: S) -> i32;
    fn cairo_create(s: P) -> P;
    fn cairo_destroy(c: P);
    fn cairo_surface_destroy(s: P);
}
fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}
const GOLD: u32 = 0xffc458;
const TEXT: u32 = 0xe4edf2;
const BLUE: u32 = 0x84dae7;
const DIM: u32 = 0x92aabb;
struct Panel {
    window: P,
    base: P,
    status: String,
    outputs: [String; 9],
    tiles: [P; 9],
}
struct Tile {
    panel: *mut Panel,
    i: usize,
    hover: bool,
    pix: P,
}
unsafe fn color(c: P, v: u32, a: f64) {
    cairo_set_source_rgba(
        c,
        (v >> 16) as f64 / 255.,
        ((v >> 8) & 255) as f64 / 255.,
        (v & 255) as f64 / 255.,
        a,
    )
}
unsafe fn rect(c: P, x: f64, y: f64, w: f64, h: f64, v: u32) {
    color(c, v, 1.);
    cairo_rectangle(c, x, y, w, h);
    cairo_fill(c)
}
unsafe fn line(c: P, x: f64, y: f64, u: f64, v: f64, t: f64, col: u32) {
    color(c, col, 1.);
    cairo_set_line_width(c, t);
    cairo_move_to(c, x, y);
    cairo_line_to(c, u, v);
    cairo_stroke(c)
}
unsafe fn label(c: P, x: f64, y: f64, size: f64, v: u32, s: &str, b: bool) {
    cairo_select_font_face(c, c"DejaVu Sans".as_ptr(), 0, b as i32);
    cairo_set_font_size(c, size);
    color(c, v, 1.);
    cairo_move_to(c, x, y);
    cairo_show_text(c, cs(s).as_ptr())
}
unsafe fn background(c: P, p: &Panel) {
    rect(c, 0., 0., 840., 632., 0x090f19);
    for k in 0..260 {
        let x = ((k * 353 + 17) % 840) as f64;
        let y = ((k * k * 19 + 43 * k + 37) % 631) as f64;
        rect(
            c,
            x,
            y,
            1.,
            1.,
            if k % 7 == 0 { 0x8699aa } else { 0x364757 },
        )
    }
    for sign in [-1., 1.] {
        let x = 52.;
        for (a, b, u, v) in [(0., 18., 21., 60.), (21., 60., 6., 53.), (6., 53., 0., 36.)] {
            line(c, x + sign * a, b, x + sign * u, v, 3., GOLD)
        }
    }
    rect(c, 50., 49., 4., 12., BLUE);
    label(c, 91., 47., 26., GOLD, "N I N E W A L L", true);
    label(
        c,
        93.,
        66.,
        11.,
        DIM,
        "О Б О И   Р А Б О Ч И Х   С Т О Л О В",
        true,
    );
    for k in 0..11 {
        rect(
            c,
            593. + k as f64 * 7.,
            36.,
            4.,
            12.,
            if k < 7 { BLUE } else { 0x314459 },
        )
    }
    rect(c, 24., 82., 792., 1., 0x374455);
    rect(c, 24., 82., 86., 2., GOLD);
    label(
        c,
        24.,
        108.,
        12.,
        TEXT,
        "Выберите стол, чтобы сменить обои",
        false,
    );
    label(c, 632., 108., 11., GOLD, "◆", true);
    label(c, 650., 108., 11., DIM, "Активен на мониторе", false);
    rect(c, 24., 590., 792., 1., 0x344455);
    label(c, 24., 615., 12., BLUE, &p.status, false);
    let n = (1..=9).filter(|i| photo(*i).exists()).count();
    label(
        c,
        687.,
        615.,
        11.,
        DIM,
        &format!("ЗАДАНО    {n}  /  9"),
        true,
    );
}
unsafe fn paint(c: P, t: &Tile, focus: bool) {
    let hi = t.hover || focus;
    if t.i == 0 {
        rect(c, 0., 0., 132., 36., if hi { 0x344857 } else { 0x192936 });
        label(
            c,
            12.,
            23.,
            13.,
            if hi { GOLD } else { TEXT },
            "Автозапуск",
            true,
        );
        label(c, 111., 23., 15., BLUE, "›", true);
        return;
    }
    let name = &(*t.panel).outputs[t.i - 1];
    let active = !name.is_empty();
    let edge = if active {
        GOLD
    } else if hi {
        BLUE
    } else {
        0x486275
    };
    rect(c, 0., 0., 256., 144., if hi { 0x182e40 } else { 0x101e2b });
    if t.pix.is_null() {
        for k in 1..16 {
            rect(c, k as f64 * 16., 1., 1., 142., 0x1b3040)
        }
        for k in 1..9 {
            rect(c, 1., k as f64 * 16., 254., 1., 0x1b3040)
        }
        rect(c, 112., 60., 32., 3., if hi { GOLD } else { BLUE });
        rect(c, 127., 46., 3., 32., if hi { GOLD } else { BLUE });
        label(
            c,
            if hi { 92. } else { 107. },
            102.,
            14.,
            TEXT,
            if hi { "Выбрать" } else { "Пусто" },
            true,
        );
    } else {
        let w = gdk_pixbuf_get_width(t.pix) as f64;
        let h = gdk_pixbuf_get_height(t.pix) as f64;
        let k = (256. / w).max(144. / h);
        cairo_save(c);
        cairo_rectangle(c, 0., 0., 256., 144.);
        cairo_clip(c);
        cairo_translate(c, (256. - w * k) / 2., (144. - h * k) / 2.);
        cairo_scale(c, k, k);
        gdk_cairo_set_source_pixbuf(c, t.pix, 0., 0.);
        cairo_paint(c);
        cairo_restore(c);
        if hi {
            rect(c, 0., 112., 256., 32., 0x0a1926);
            label(c, 69., 133., 13., BLUE, "Сменить обои", true)
        }
    }
    if video(t.i as u64).exists() {
        rect(c, 174., 6., 76., 24., 0x101923);
        label(c, 181., 23., 12., BLUE, "▶ Видео", true);
    }
    let thick = if hi || active { 2. } else { 1. };
    for y in [0., 144. - thick] {
        rect(c, 0., y, 256., thick, edge)
    }
    for x in [0., 256. - thick] {
        rect(c, x, 0., thick, 144., edge)
    }
    rect(c, 0., 0., 43., 29., if active { GOLD } else { 0x284255 });
    label(
        c,
        10.,
        20.,
        16.,
        if active { 0x101820 } else { TEXT },
        &format!("0{}", t.i),
        true,
    );
    if active {
        rect(c, 43., 0., 107., 29., 0x101923);
        label(
            c,
            50.,
            19.,
            12.,
            GOLD,
            &name.chars().take(11).collect::<String>(),
            true,
        )
    }
    for (x, y, sx, sy) in [
        (255., 1., -1., 1.),
        (1., 143., 1., -1.),
        (255., 143., -1., -1.),
    ] {
        line(c, x, y, x + sx * 12., y, 2., edge);
        line(c, x, y, x, y + sy * 12., 2., edge)
    }
}
unsafe fn thumb(path: &OsStr) -> P {
    let path = CString::new(path.as_bytes()).unwrap();
    let pix = gdk_pixbuf_new_from_file_at_scale(path.as_ptr(), 456, 456, 1, nil());
    if pix.is_null() {
        return pix;
    }
    let result = gdk_pixbuf_apply_embedded_orientation(pix);
    g_object_unref(pix);
    result
}
unsafe fn update(w: P, p: *mut Panel) {
    if let Ok(out) = Command::new("hyprctl").args(["-j", "monitors"]).output() {
        if let Ok(rows) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) {
            (*p).outputs = Default::default();
            for row in rows {
                if let (Some(i @ 1..=9), Some(n)) =
                    (row["activeWorkspace"]["id"].as_u64(), row["name"].as_str())
                {
                    (*p).outputs[i as usize - 1] = n.replace('\0', "");
                }
            }
        }
    }
    gtk_widget_queue_draw(w)
}
fn wake() -> bool {
    let Some(d) = runtime() else { return false };
    if !d.join(".socket2.sock").exists() {
        return false;
    }
    if UnixDatagram::unbound()
        .and_then(|s| s.send_to(b"r", d.join("ninewall-rs.sock")))
        .is_ok()
    {
        return true;
    }
    Command::new(dir().join("ninewall-watch"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}
unsafe fn autostart(p: *mut Panel) -> String {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env::var_os("HOME").unwrap()).join(".config"))
        .join("hypr");
    let mut path = base.join("hyprland.lua");
    if !path.is_file() {
        path = base.join("hyprland.conf")
    }
    let Ok(old) = fs::read_to_string(&path) else {
        return "Конфиг Hyprland не найден. Установлен XDG-автозапуск.".into();
    };
    if old.contains("ninewall-watch") {
        return "Автозапуск уже есть в конфигурации Hyprland.".into();
    }
    let legacy = old.contains("ninewall/wall.py");
    let question = if legacy {
        "Обновить старый автозапуск NineWall в"
    } else {
        "Добавить запуск NineWall в"
    };
    let dialog=gtk_message_dialog_new((*p).window,1,2,4,c"%s".as_ptr(),cs(&format!("{question} {}?\n\nЭто нужно, если XDG-автозапуск не работает. Будет создана резервная копия.",path.display())).as_ptr());
    let ok = gtk_dialog_run(dialog) == -8;
    gtk_widget_destroy(dialog);
    if !ok {
        return "Изменения отменены".into();
    }
    let watch = dir().join("ninewall-watch");
    let cmd = format!(
        "'{}'",
        watch.display().to_string().replace(char::from(39), "'\\''")
    );
    if cmd.contains("]]") || cmd.contains(['\n', '\r', '#', '$']) {
        return "Для этого пути используйте XDG-автозапуск.".into();
    }
    let s = if path.ends_with("hyprland.lua") {
        format!("\nhl.on(\"hyprland.start\", function() hl.exec_cmd([[{cmd}]]) end)\n")
    } else {
        format!("\nexec-once = {cmd}\n")
    };
    let mut updated = old.clone();
    if legacy {
        let py = dir().join("wall.py");
        let legacy_cmd = format!("/usr/bin/python3 {} --watch", py.display());
        let legacy_line = if path.ends_with("hyprland.lua") {
            format!(r#"hl.on("hyprland.start", function() hl.exec_cmd([[{legacy_cmd}]]) end)"#)
        } else {
            format!("exec-once = {legacy_cmd}")
        };
        if !old.lines().any(|l| l == legacy_line) {
            return "Нестандартный запуск wall.py. Проверьте конфиг Hyprland.".into();
        }
        updated = old
            .lines()
            .filter(|l| *l != legacy_line)
            .collect::<Vec<_>>()
            .join("\n");
    }
    updated.push_str(&s);
    let key = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let target = match path.canonicalize() {
        Ok(t) => t,
        Err(_) => return "Не удалось открыть конфиг".into(),
    };
    let tmp = target.with_extension(format!("ninewall-{key}.tmp"));
    if fs::copy(&target, path.with_extension(format!("ninewall-{key}.bak")))
        .and_then(|_| fs::copy(&target, &tmp))
        .and_then(|_| fs::write(&tmp, updated))
        .and_then(|_| fs::rename(&tmp, &target))
        .is_ok()
    {
        "Автозапуск добавлен в конфиг Hyprland."
    } else {
        "Ошибка записи конфигурации."
    }
    .into()
}
unsafe fn choose(w: P, t: *mut Tile) {
    let p = (*t).panel;
    let i = (*t).i;
    if i == 0 {
        (*p).status = autostart(p);
        gtk_widget_queue_draw((*p).base);
        return;
    }
    let d = gtk_file_chooser_native_new(
        cs(&format!("Обои для стола {i}")).as_ptr(),
        (*p).window,
        0,
        c"Выбрать".as_ptr(),
        c"Отмена".as_ptr(),
    );
    let f = gtk_file_filter_new();
    gtk_file_filter_set_name(
        f,
        c"Обои · PNG, JPEG, GIF, MP4, M4V, MOV, WebM, MKV, AVI".as_ptr(),
    );
    for s in [
        c"image/png",
        c"image/jpeg",
        c"image/gif",
        c"video/mp4",
        c"video/x-m4v",
        c"video/quicktime",
        c"video/webm",
        c"video/x-matroska",
        c"video/x-msvideo",
    ] {
        gtk_file_filter_add_mime_type(f, s.as_ptr())
    }
    gtk_file_chooser_add_filter(d, f);
    let file = if gtk_native_dialog_run(d) == -3 {
        gtk_file_chooser_get_filename(d)
    } else {
        nil()
    };
    gtk_native_dialog_destroy(d);
    g_object_unref(d);
    if file.is_null() {
        return;
    }
    let src = OsStr::from_bytes(CStr::from_ptr(file).to_bytes());
    let tmp = dir().join(format!(".{i}-{}.tmp", std::process::id()));
    let dst = dir().join(format!("{i}.img"));
    let source = std::path::Path::new(src);
    let movie = animated(source);
    let clip = video(i as u64);
    let staging = tmp.with_extension("clip");
    let ready = if movie {
        poster(source, &tmp) && fs::copy(src, &staging).is_ok()
    } else {
        fs::copy(src, &tmp).is_ok()
    };
    let pix = if ready { thumb(tmp.as_os_str()) } else { nil() };
    g_free(file.cast());
    if pix.is_null()
        || (movie && fs::rename(&staging, &clip).is_err())
        || fs::rename(&tmp, &dst).is_err()
    {
        let _ = fs::remove_file(staging);
        if !pix.is_null() {
            g_object_unref(pix)
        }
        let _ = fs::remove_file(tmp);
        (*p).status = "Ошибка загрузки. Проверьте файл, FFmpeg и место на диске.".into();
    } else {
        if !(*t).pix.is_null() {
            g_object_unref((*t).pix)
        }
        (*t).pix = pix;
        if !movie {
            let _ = fs::remove_file(clip);
        }
        let _ = fs::remove_file(dir().join(format!("{i}.png")));
        let connected = wake();
        (*p).status = if movie && !player() {
            "Сохранён первый кадр. Для анимации установите mpvpaper.".into()
        } else if connected && movie {
            format!("Стол 0{i}   /   Видео сохранено   •   Без звука")
        } else if connected {
            format!("Стол 0{i}   /   Обои сохранены")
        } else {
            "Сохранено. Для применения откройте сеанс Hyprland.".into()
        };
        gtk_widget_queue_draw(w);
    }
    gtk_widget_queue_draw((*p).base)
}
unsafe extern "C" fn draw(w: P, c: P, t: *mut Tile) -> i32 {
    paint(c, &*t, gtk_widget_has_focus(w) != 0);
    1
}
unsafe extern "C" fn base(_: P, c: P, p: *mut Panel) -> i32 {
    background(c, &*p);
    1
}
unsafe extern "C" fn enter(w: P, _: P, t: *mut Tile) -> i32 {
    (*t).hover = true;
    gtk_widget_queue_draw(w);
    0
}
unsafe extern "C" fn leave(w: P, _: P, t: *mut Tile) -> i32 {
    (*t).hover = false;
    gtk_widget_queue_draw(w);
    0
}
unsafe extern "C" fn click(w: P, e: P, t: *mut Tile) -> i32 {
    let mut n = 0;
    gdk_event_get_button(e, &mut n);
    if n == 1 {
        gtk_widget_grab_focus(w);
        choose(w, t)
    }
    1
}
unsafe extern "C" fn key(w: P, e: P, t: *mut Tile) -> i32 {
    let mut n = 0;
    gdk_event_get_keyval(e, &mut n);
    if (49..=57).contains(&n) {
        let tile = (*(*t).panel).tiles[(n - 49) as usize];
        gtk_widget_grab_focus(tile);
        gtk_widget_queue_draw(tile);
        return 1;
    }
    if matches!(n, 32 | 65293 | 65421) {
        choose(w, t);
        return 1;
    }
    0
}
unsafe extern "C" fn focused(w: P, _: P, p: *mut Panel) -> i32 {
    update(w, p);
    0
}
unsafe extern "C" fn quit(_: P, _: P) {
    gtk_main_quit()
}
unsafe fn on(w: P, n: &CStr, cb: P, t: P) {
    g_signal_connect_data(w, n.as_ptr(), cb, t, nil(), 0);
}
unsafe fn area(f: P, x: i32, y: i32, w: i32, h: i32) -> P {
    let a = gtk_drawing_area_new();
    gtk_widget_set_size_request(a, w, h);
    gtk_fixed_put(f, a, x, y);
    a
}
fn main() {
    unsafe {
        let preview = env::args().nth(1).as_deref() == Some("--preview");
        let p = Box::into_raw(Box::new(Panel {
            window: nil(),
            base: nil(),
            outputs: Default::default(),
            tiles: [nil(); 9],
            status: "1–9   Выбрать стол       Enter   Открыть файл       •   Автосохранение".into(),
        }));
        let mut fixed = nil();
        let mut surf = nil();
        let mut cr = nil();
        if preview {
            (*p).outputs[0] = "DP-1".into();
            (*p).outputs[4] = "HDMI-A-1".into();
            surf = cairo_image_surface_create(0, 840, 632);
            cr = cairo_create(surf);
            background(cr, &*p);
        } else {
            gtk_init(nil(), nil());
            if runtime().is_some_and(|d| d.join("ninewall.sock").exists()) {
                (*p).status =
                    "Старая версия активна. Проверьте автозапуск и перезайдите в сеанс.".into()
            } else if !wake() {
                (*p).status = "Нет подключения к Hyprland".into()
            }
            let w = gtk_window_new(0);
            (*p).window = w;
            gtk_window_set_title(w, c"NineWall · Обои".as_ptr());
            gtk_window_set_resizable(w, 0);
            gtk_window_set_icon_from_file(
                w,
                cs(&dir().join("icon.svg").to_string_lossy()).as_ptr(),
                nil(),
            );
            fixed = gtk_fixed_new();
            gtk_container_add(w, fixed);
            (*p).base = area(fixed, 0, 0, 840, 632);
            on((*p).base, c"draw", base as P, p.cast());
            on(w, c"destroy", quit as P, nil());
            on(w, c"focus-in-event", focused as P, p.cast());
        }
        for i in 0..=9 {
            let (x, y, w, h) = if i == 0 {
                (684, 24, 132, 36)
            } else {
                (
                    24 + 268 * ((i - 1) % 3) as i32,
                    128 + 156 * ((i - 1) / 3) as i32,
                    256,
                    144,
                )
            };
            let pix = if i > 0 {
                thumb(photo(i as u64).as_os_str())
            } else {
                nil()
            };
            let t = Box::into_raw(Box::new(Tile {
                panel: p,
                i,
                hover: false,
                pix,
            }));
            if preview {
                cairo_save(cr);
                cairo_translate(cr, x as f64, y as f64);
                paint(cr, &*t, false);
                cairo_restore(cr);
            } else {
                let a = area(fixed, x, y, w, h);
                if i > 0 {
                    (*p).tiles[i - 1] = a
                }
                gtk_widget_set_can_focus(a, 1);
                gtk_widget_add_events(a, (1 << 8) | (1 << 9) | (1 << 12) | (1 << 13) | (1 << 10));
                gtk_widget_set_tooltip_text(
                    a,
                    cs(&if i == 0 {
                        "Настроить запуск через Hyprland".into()
                    } else {
                        format!("Стол {i} · Выбрать обои")
                    })
                    .as_ptr(),
                );
                for (n, cb) in [
                    (c"draw", draw as P),
                    (c"enter-notify-event", enter as P),
                    (c"leave-notify-event", leave as P),
                    (c"button-release-event", click as P),
                    (c"key-press-event", key as P),
                ] {
                    on(a, n, cb, t.cast())
                }
            }
        }
        if preview {
            assert_eq!(
                cairo_surface_write_to_png(surf, c"NineWall.png".as_ptr()),
                0
            );
            cairo_destroy(cr);
            cairo_surface_destroy(surf)
        } else {
            gtk_widget_show_all((*p).window);
            gtk_main()
        }
    }
}
