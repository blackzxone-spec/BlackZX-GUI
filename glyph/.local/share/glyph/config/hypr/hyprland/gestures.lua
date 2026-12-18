local vars = require("variables")

hl.config({
    gestures = {
        workspace_swipe_distance                 = 700,
        workspace_swipe_cancel_ratio             = 0.15,
        workspace_swipe_min_speed_to_force       = 5,
        workspace_swipe_direction_lock           = true,
        workspace_swipe_direction_lock_threshold = 10,
        workspace_swipe_create_new               = true,
    },
})

-- Свайп workspace-swipe (вертикаль) перенесён в user.lua — там все свои жесты трекпада
hl.gesture({ fingers = vars.gestureFingers, direction = "up", action = "special", workspace_name = "special" })
-- [отключено] жест 4 пальцев вниз теперь обрабатывается trackpad_gestures.py (закрытие окна) — дубль закомментирован
-- hl.gesture({
--     fingers   = vars.gestureFingers,
--     direction = "down",
--     action    = function()
--         hl.dispatch(hl.dsp.workspace.toggle_special("special"))
--     end,
-- })
hl.gesture({
    fingers   = vars.gestureFingersMore,
    direction = "down",
    action    = function()
        hl.exec_cmd(vars.sleepGestureCmd)
    end,
})
