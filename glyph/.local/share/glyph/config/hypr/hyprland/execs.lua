local vars = require("variables")
local fn   = require("hyprland.functions")

hl.on("hyprland.start", function()
    -- во вложенной сессии системные демоны уже работают снаружи
    if vars.nested then return end

    -- Keyring and auth
--     hl.exec_cmd("gnome-keyring-daemon --start --components=secrets")
--     hl.exec_cmd("/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1")

    -- Clipboard history
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")

    -- Solaar: Logitech MX Master 3S — боковое колесо переключает воркспейсы (правила Solaar + thumb-ws)
    hl.exec_cmd("solaar --window=hide")

    -- Auto delete trash 30 days old
    hl.exec_cmd("trash-empty 30")

    -- Cursors
    hl.exec_cmd("hyprctl setcursor " .. vars.cursorTheme .. " " .. vars.cursorSize)
    hl.exec_cmd("gsettings set org.gnome.desktop.interface cursor-theme " .. vars.cursorTheme)
    hl.exec_cmd("gsettings set org.gnome.desktop.interface cursor-size " .. vars.cursorSize)

    -- Location provider (отключён в 1.2)
    -- hl.exec_cmd("/usr/lib/geoclue-2.0/demos/agent") -- ОТСЕЧЕНО 1.2: не используется на этом десктопе, лишний фоновый агент

    -- Forward bluetooth media commands to MPRIS (отключён в 1.2)
    -- hl.exec_cmd("mpris-proxy") -- ОТСЕЧЕНО 1.2: лишний фоновый агент (медиа-команды Bluetooth)

    -- hypridle поднимает шелл (Rules.idle): тайминги из house rules → ~/.config/demonshot/hypridle.conf

    -- VPN client (Clash Verge) — GUI НЕ автозапускается (2026-12-12, vpn-headless-gui):
    -- headless-ядро уже работает со старта системы через clash-verge-service (enabled, ~93 MB, root);
    -- GUI открывается вручную кликом по иконке «Clash Verge» в меню приложений (~660 MB по запросу)
    -- hl.exec_cmd("/usr/bin/clash-verge") -- ОТСЕЧЕНО: GUI on-demand из меню; ядро = clash-verge-service

    -- Bluetooth trackpad auto-reconnect on session start
    hl.exec_cmd("sleep 5 && bluetoothctl connect C9:8C:17:A8:33:B8 >/dev/null 2>&1 || true")

    -- Logitech MX Master 3S (BT): автопереподключение + тихий solaar для настройки устройства
    -- (профиль: ~/.config/solaar/config.yaml; ввод мыши работает и без solaar — через uhid-прокси ядра)
    hl.exec_cmd("sleep 8 && bluetoothctl connect D9:C9:68:63:DC:48 >/dev/null 2>&1 || true")
    -- hl.exec_cmd("solaar -w hide") -- RAM-тюнинг 2026-12-23: on-demand (115 MiB + триггер Xwayland 112 MiB); откат: ~/backups/ram-tune-2026-12-23/restore.sh

    -- Desktop essentials (rice-independent)
    hl.exec_cmd("/home/blzx/.local/bin/waybar-watch") -- панель по наведению: 3с в памяти, потом выгрузка
    hl.exec_cmd("/home/blzx/.local/bin/dock-watch") -- SW-dock снизу по наведению, выгрузка 3с
    hl.exec_cmd("mako")
    -- hl.exec_cmd("wl-paste --watch cliphist store") -- ОТСЕЧЕНО 1.2: дубль двух watcherов выше (text/image)

    -- Обои: по воркспейсам через hyprpaper (скрипт имеет защиту от двойного запуска с hyprland.conf)
    -- hl.exec_cmd("pkill swaybg; swaybg -i /home/blzx/Pictures/Wallpapers/Star-Wars-Darth-Vader-helmet_3840x2160.jpg -m fill")
    -- Обои по воркспейсам 1–9: автозапуск включён 2026-12-26 (скрипт сам поднимает hyprpaper; защита от двойного запуска внутри)
    -- hl.exec_cmd("~/.local/bin/hypr-workspace-wallpapers.sh")  -- ОТКЛ 2026-12-28: гонка с NineWall (ninewall-watch/swaybg); обои применяет NineWall
    hl.exec_cmd("~/.local/share/ninewall/ninewall-watch")  -- NineWall: обои по столам 1–9 (swaybg), единственный менеджер обоев — 2026-12-28

end)

-- Resizer listener
hl.on("window.title", function(win)
    local d = {
        hl.dsp.window.float({ action = "on", window = win }),
        hl.dsp.window.center({ window = win }),
    }
    local pip = fn.move_actions(win) or {}

    fn.resizer(win, "Bitwarden", 20, 54, d, true)
    fn.resizer(win, "Picture[- ]in[- ][Pp]icture", 0, 0, pip, false)
end)

hl.on("window.open", function(win)
    local d = {
        hl.dsp.window.float({ action = "on", window = win }),
        hl.dsp.window.center({ window = win }),
    }
    local pip = fn.move_actions(win) or {}

    fn.resizer(win, "Bitwarden", 20, 54, d, true)
    fn.resizer(win, "Picture[- ]in[- ][Pp]icture", 0, 0, pip, false)
end)
