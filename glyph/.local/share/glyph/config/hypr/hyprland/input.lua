local vars = require("variables")

hl.config({
    input = {
        kb_layout          = "us,ru",
        kb_options         = "grp:alt_shift_toggle",
        numlock_by_default = false,
        repeat_delay       = 250,
        repeat_rate        = 35,
        focus_on_close     = 1,

        touchpad           = {
            natural_scroll       = true,
            disable_while_typing = vars.touchpadDisableTyping,
            scroll_factor        = vars.touchpadScrollFactor,
        },
    },

    binds = {
        scroll_event_delay = 0,
    },

    cursor = {
        hotspot_padding = 1,
    },
})

-- MX Master 3S: линейный профиль «как в Windows» (имя устройства из `hyprctl devices`)
-- shortcut: если мышь перестанет определяться — сверить имя через `hyprctl devices | grep -A2 mice`
-- accel_profile: flat = выкл. акселерацию (линейная кривая); adaptive = «плавающая» криволинейная
hl.device({
    name          = "logitech-usb-receiver-mouse",
    sensitivity   = 0.0,
    accel_profile = "flat",
    scroll_factor = 0.7,
})
