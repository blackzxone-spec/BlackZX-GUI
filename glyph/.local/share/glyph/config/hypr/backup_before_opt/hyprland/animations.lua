hl.config({
    animations = {
        enabled = true,
    },
})

-- Быстрые минималистичные анимации
hl.curve("standard", { type = "bezier", points = { { 0.2, 0 }, { 0, 1 } } })

hl.animation({ leaf = "windowsIn",  enabled = true, speed = 6, bezier = "standard" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 6, bezier = "standard" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 6, bezier = "standard" })
hl.animation({ leaf = "fade",       enabled = true, speed = 6, bezier = "standard" })
