local scheme = require("scheme.demonshot")
local home   = os.getenv("HOME")

-- DEMONSHOT_NESTED=1 Hyprland -c …/rice/config/hypr/hyprland.lua — вложенная сессия для отладки:
-- системные демоны уже работают снаружи
local nested = os.getenv("DEMONSHOT_NESTED") ~= nil
-- какой шелл живой (demonshot, glyph…), решает rice: `rice switch <имя>` или приложение Rice.
-- Путь полный: ~/.local/bin в PATH у hypr нет
local rice   = home .. "/.config/quickshell/rice/rice"

return {
    ------------------
    ---- HYPRLAND ----
    ------------------

    nested                     = nested,

    -- Shell
    rice                       = rice,
    lockCmd                    = rice .. " lock", -- лок текущего шелла; второй не запускает

    -- Apps
    terminal                   = "foot", -- single-instance: новые окна из живого процесса, ~40 мс вместо ~400
    browser                    = home .. "/.local/bin/brave-intel",
    fileExplorer               = "thunar",
    audioSettings              = "pavucontrol",
    -- программы спец-воркспейсов (запускаются, если там пусто) и редактор. Бинды читают их при нажатии,
    -- так что свои — в user.lua: require("variables").apps.editor = "codium". Не установлено — откроется пустой
    -- воркспейс. telegram и spotify ставит install.sh --with
    apps                       = {
        sysmon        = "foot --app-id=btop -T btop btop",
        music         = "spotify-launcher",
        communication = "Telegram",
    },

    -- Touchpad
    touchpadDisableTyping      = false,
    touchpadScrollFactor       = 0.3,
    gestureFingers             = 4,
    workspaceSwipeFingers      = 3,
    gestureFingersMore         = 5,

    -- Blur
    blurEnabled                = false, -- 1.2: размытие отключено
    blurSpecialWs              = false,
    blurPopups                 = true,
    blurInputMethods           = true,
    blurSize                   = 8,
    blurPasses                 = 2,
    blurXray                   = false,

    -- Shadow
    -- лёгкое красное свечение у фокуса
    shadowEnabled              = false, -- 1.2: тени отключены
    shadowRange                = 10,
    shadowRenderPower          = 4,
    shadowColour               = "rgba(" .. scheme.crimson .. "20)",

    -- Gaps
    workspaceGaps              = 15,
    windowGapsIn               = 6,
    windowGapsOut              = 14,

    -- Window styling
    windowOpacity              = 0.93,
    activeOpacity              = 0.93,
    inactiveOpacity              = 0.93,
    windowRounding             = 8,
    windowBorderSize           = 2,
    activeWindowBorderColour   = {
        colors = { "rgb(FFE81F)", "rgb(8A6D00)" },
        angle = 135,
    },
    inactiveWindowBorderColour = "rgb(3A3406)",

    -- Misc
    volumeStep                 = 5,
    volumeMax                  = 100,
    cursorTheme                = "Bibata-Modern-Classic",
    cursorSize                 = 23,
    sleepGestureCmd            = "systemctl suspend-then-hibernate || systemctl suspend", -- нет гибернации — обычный сон

    ------------------
    ---- KEYBINDS ----
    ------------------

    -- Workspaces
    kbMoveWinToWs              = "SUPER + ALT",
    kbMoveWinToWsGroup         = "CTRL + SUPER + ALT",
    kbGoToWs                   = "SUPER",
    kbGoToWsGroup              = "CTRL + SUPER",
    kbNextWs                   = "CTRL + SUPER + Right",
    kbPrevWs                   = "CTRL + SUPER + Left",

    -- Window Group
    kbWindowGroupCycleNext     = "ALT + TAB",
    kbWindowGroupCyclePrev     = "SHIFT + ALT + TAB",
    kbUngroup                  = "SUPER + U",
    kbToggleGroup              = "SUPER + Comma",

    -- Window Action
    kbMoveWindow               = "SUPER + Z",
    kbResizeWindow             = "SUPER + G", -- SUPER + X занят голосовой диктовкой (push-to-talk)
    kbWindowPip                = "SUPER + ALT + backslash",
    kbPinWindow                = "SUPER + SHIFT + P", -- Super+P — vpn-договор
    kbWindowFullscreen         = "SUPER + F",
    kbWindowBorderedFullscreen = "SUPER + ALT + F",
    kbToggleWindowFloating     = "SUPER + ALT + space",
    kbCloseWindow              = "SUPER + C",

    -- Special workspaces toggles
    kbSpecialWs                = "SUPER + grave", -- перенесено с SUPER+S: конфликт с полноэкранным скриншотом (фокус прыгал в special:special, screen fade)
    kbSystemMonitorWs          = "CTRL + SHIFT + Escape",
    kbMusicWs                  = "SUPER + M",
    kbCommunicationWs          = "SUPER + D",
    kbTodoWs                   = "SUPER + R",

    -- Apps
    kbTerminal                 = "SUPER + Q",
    kbBrowser                  = "SUPER + W",
    kbEditor                   = "SUPER + SHIFT + K",
    kbFileExplorer             = "SUPER + E",

    -- Misc
    kbSession                  = "CTRL + ALT + Delete",
    kbPower                    = "SUPER + Escape",
    kbAltar                    = "SUPER + ALT + Space", -- перенесено 2026-12-27: SUPER+Space отдан под window-toggle-expand
    kbLock                     = "SUPER + L",
    kbRestoreLock              = "SUPER + ALT + L",
}
